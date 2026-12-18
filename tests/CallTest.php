<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Tests;

use Tak\Tgcalls\Driver;

use Tak\Tgcalls\Event;

use Tak\Tgcalls\Parsers;

use Tak\Liveproto\Tl\Schema;

use Tak\Liveproto\Errors\RpcError;

use Tak\Liveproto\Tests\MockDc;

use TgCalls\CallType;

use TgCalls\StreamMode;

use TgCalls\StreamDevice;

use TgCalls\MediaSource;

use TgCalls\ConnectionMode;

use TgCalls\ConnectionState;

use TgCalls\AudioDescription;

use function Tak\Tgcalls\parse_connections;

use function Tak\Asyncio\delay;

const ALICE = 1001;

const BOB = 2002;

function exchange(MockDc $dc,Driver $alice,Driver $bob,array $connections = array()) : \ArrayObject {
	$log = new \ArrayObject(array('signals'=>0,'discarded'=>0));
	$protocol = fn() : object => Schema::create('phoneCallProtocol',['udp_p2p'=>true,'udp_reflector'=>true] + array_diff_key(tgcalls_get_protocol(),['udp_p2p'=>true,'udp_reflector'=>true]));
	$call = fn(string $name,int $access_hash,array $fields = array()) : object => Schema::create('updatePhoneCall',['phone_call'=>Schema::create($name,['id'=>777,'access_hash'=>$access_hash,'date'=>time(),'admin_id'=>ALICE,'participant_id'=>BOB,'protocol'=>$protocol()] + $fields)]);
	$answer = fn(object $update) : object => Schema::create('phone.phoneCall',['phone_call'=>$update->phone_call,'users'=>array()]);
	$dc->handlers['phone.requestCall'] = function(object $request) use($alice,$bob,$call,$answer,$log) : object {
		$log['g_a_hash'] = $request->g_a_hash;
		$bob->client->handler->broadcastUpdate($call('phoneCallRequested',22,['g_a_hash'=>$request->g_a_hash]));
		$alice->client->handler->broadcastUpdate($call('phoneCallWaiting',11));
		return $answer($call('phoneCallWaiting',11));
	};
	$dc->handlers['phone.acceptCall'] = function(object $request) use($alice,$call,$answer,$log) : object {
		$log['accepted'] = $request->peer->access_hash;
		$alice->client->handler->broadcastUpdate($call('phoneCallAccepted',11,['g_b'=>$request->g_b]));
		return $answer($call('phoneCallWaiting',22));
	};
	$dc->handlers['phone.confirmCall'] = function(object $request) use($bob,$call,$answer,$log,$connections) : object {
		$log['fingerprint'] = $request->key_fingerprint;
		$fields = ['p2p_allowed'=>true,'g_a_or_b'=>$request->g_a,'key_fingerprint'=>$request->key_fingerprint,'connections'=>$connections,'start_date'=>time()];
		$bob->client->handler->broadcastUpdate($call('phoneCall',22,$fields));
		return $answer($call('phoneCall',11,$fields));
	};
	$dc->handlers['phone.sendSignalingData'] = function(object $request) use($alice,$bob,$log) : object {
		$log['signals']++;
		$target = $request->peer->access_hash === 11 ? $bob : $alice;
		$target->client->handler->broadcastUpdate(Schema::create('updatePhoneCallSignalingData',['phone_call_id'=>$request->peer->id,'data'=>$request->data]));
		return Schema::create('boolTrue');
	};
	return $log;
}

test('call : the driver needs a connected client and a current extension',function() : void {
	$dc = telegram();
	$client = \Tak\Liveproto\Tests\client($dc);
	throws(\InvalidArgumentException::class,fn() : object => new Driver(client : $client,chat_id : BOB),'not connected');
	$client->connect();
	$driver = new Driver(client : $client,chat_id : BOB,enabledEvents : array(Event::Upgrade,'upgrade',null));
	Suite::$opened []= $driver;
	truthy(intval(strval($driver)) > 2);
	same(3,$driver->get_dh_config()->g);
	same(1,$dc->count('messages.getDhConfig'));
	same(tgcalls_get_protocol()['library_versions'],$driver->get_protocol()->library_versions);
	same('phoneCallProtocol',$driver->get_protocol()->getClass());
});

test('call : a group call reports its own state through the event loop',function() : void {
	$driver = driver(telegram(),-1001234567890,array(Event::Upgrade));
	$received = collect($driver,Event::Upgrade);
	truthy(json_validate($driver->create()));
	same(true,$driver->set_stream(microphone : new AudioDescription(media_source : MediaSource::FILE,input : audio(),sample_rate : 48000,channel_count : 2)));
	same(true,$driver->mute());
	eventually(fn() : bool => count($received) > 0 and $received[count($received) - 1]->muted);
	same(-1001234567890,$received[0]->chat_id);
	same(true,$driver->unmute());
	eventually(fn() : bool => $received[count($received) - 1]->muted === false);
	same(true,$driver->stop());
	$driver->close();
	$count = count($received);
	$driver->close();
	delay(0.05);
	same($count,count($received));
});

test('call : an outgoing and an incoming private call meet through the update handler',function() : void {
	$dc = telegram();
	$alice = driver($dc,BOB,array(Event::Signaling,Event::Connection));
	$bob = driver($dc,ALICE,array(Event::Signaling,Event::Connection));
	$log = exchange($dc,$alice,$bob);
	$states = array(collect($alice,Event::Connection),collect($bob,Event::Connection));
	$handlers = array();
	foreach(array($alice,$bob) as $driver):
		$driver->create(p2p : true);
		$driver->set_stream(microphone : new AudioDescription(media_source : MediaSource::FILE,input : audio(10,true),sample_rate : 48000,channel_count : 2,keep_open : true));
		$handlers []= $driver->createUpdateHandler();
	endforeach;
	$g_a_hash = $alice->init_exchange();
	$request = $alice->client->phone->requestCall(user_id : $alice->client->inputUser(user_id : BOB,access_hash : 0),random_id : random_int(0,0x7fffffff),g_a_hash : $g_a_hash,protocol : $alice->get_protocol());
	same('phoneCallWaiting',$request->phone_call->getClass());
	eventually(fn() : bool => isset($log['fingerprint']));
	same(22,$log['accepted']);
	eventually(fn() : bool => array_key_exists(BOB,$handlers[0]->calls) and array_key_exists(ALICE,$handlers[1]->calls));
	same(array(777,11),array($handlers[0]->calls[BOB]->id,$handlers[0]->calls[BOB]->access_hash));
	same(array(777,22),array($handlers[1]->calls[ALICE]->id,$handlers[1]->calls[ALICE]->access_hash));
	same(BOB,$handlers[0]->getInfo(777));
	same(null,$handlers[0]->getInfo(778));
	eventually(fn() : bool => $log['signals'] >= 2,10,'The two sides did not exchange signaling data');
	same($alice->emojis_fingerprint(),$bob->emojis_fingerprint());
	same(array(CallType::P2P,CallType::P2P),array($alice->call_type(),$bob->call_type()));
	eventually(fn() : bool => in_array(ConnectionState::CONNECTED,array_map(fn(object $update) : object => $update->state,$states[0]->getArrayCopy()),true) and in_array(ConnectionState::CONNECTED,array_map(fn(object $update) : object => $update->state,$states[1]->getArrayCopy()),true),20,'The two sides did not connect to each other');
	$frames = collect($bob,Event::Frame);
	same(0,inside($bob,'events',\Tak\Tgcalls\Wrapper::class)->enable_frame_updates());
	same(true,$bob->set_stream(stream_mode : StreamMode::PLAYBACK,microphone : new AudioDescription(media_source : MediaSource::EXTERNAL,input : strval(null),sample_rate : 48000,channel_count : 2)));
	eventually(fn() : bool => empty(array_filter($frames->getArrayCopy(),fn(object $frame) : bool => strlen(trim($frame->frame_data,chr(0))) > 0)) === false,20,'The callee did not receive the audio of the caller');
	same(array(ALICE,StreamMode::PLAYBACK,StreamDevice::MICROPHONE,1920,1),array($frames[0]->chat_id,$frames[0]->mode,$frames[0]->device,strlen($frames[0]->frame_data),$frames[0]->count));
	truthy($frames[0]->ssrc > 0 and $frames[0]->timestamp > 0);
	$push = fn(Driver $driver) : null => $driver->client->handler->broadcastUpdate(Schema::create('updatePhoneCall',['phone_call'=>Schema::create('phoneCallDiscarded',['id'=>777,'reason'=>Schema::create('phoneCallDiscardReasonHangup'),'duration'=>1])]));
	$push($alice);
	$push($bob);
	eventually(fn() : bool => empty($handlers[0]->calls) and empty($handlers[1]->calls));
	eventually(fn() : bool => empty($alice->calls()) and empty($bob->calls()));
	same(array(null,null),array(inside($alice,'cancel',\Tak\Tgcalls\Wrapper::class),inside($bob,'cancel',\Tak\Tgcalls\Wrapper::class)));
	same(array(),array_filter(inside($alice->client->handler,'handlers',\Tak\Liveproto\Handlers\Updates::class),fn(array $handler) : bool => in_array($handler['name'],array('handlePhoneCall','handleSignalingData'),true)));
	$signals = $log['signals'];
	$push($alice);
	delay(0.1);
	same($signals,$log['signals']);
	same(array(),$dc->violations);
});

test('call : a live stream asks telegram for its timestamp and its parts',function() : void {
	foreach(array('{"rtmp":true}'=>ConnectionMode::RTMP,'{"stream":true}'=>ConnectionMode::STREAM) as $params => $mode):
		$dc = telegram();
		$driver = driver($dc,-1001234567890,array(Event::Connection,Event::BroadcastTimestamp,Event::BroadcastPart));
		$handler = $driver->createUpdateHandler();
		$handler->calls[$driver->chat_id] = $driver->client->inputGroupCall(id : 5,access_hash : 6);
		$parts = collect($driver,Event::BroadcastPart);
		$requests = new \ArrayObject();
		$now = intdiv(intval(microtime(true) * 1000),1000) * 1000;
		$dc->handlers['phone.getGroupCallStreamChannels'] = fn() : object => Schema::create('phone.groupCallStreamChannels',['channels'=>array(Schema::create('groupCallStreamChannel',['channel'=>1,'scale'=>0,'last_timestamp_ms'=>$now]))]);
		$dc->handlers['upload.getFile'] = function(object $request) use($requests) : never {
			$requests->append($request);
			throw new RpcError('TIME_TOO_BIG',400);
		};
		$driver->create();
		same(true,$driver->connect($params));
		same($mode,$driver->connection_mode());
		eventually(fn() : bool => count($requests) >= 3,10,'The parts of the stream were not requested');
		same($mode === ConnectionMode::RTMP ? 1 : 0,$dc->count('phone.getGroupCallStreamChannels'));
		$location = $requests[0]->location;
		same(array('inputGroupCallStream',5,6,0),array($location->getClass(),$location->call->id,$location->call->access_hash,$location->scale));
		same($parts[0]->timestamp,$location->time_ms);
		same(array(0,$parts[0]->limit),array($requests[0]->offset,$requests[0]->limit));
		foreach($requests as $index => $request):
			$video = array_values(array_filter($parts->getArrayCopy(),fn(object $part) : bool => $part->timestamp === $request->location->time_ms and $part->channel_id > 0));
			same(empty($video) ? array(null,null) : array($video[0]->channel_id,2),array($request->location->video_channel,$request->location->video_quality),'The part '.$index.' was requested from the wrong channel');
		endforeach;
		same($mode === ConnectionMode::RTMP,in_array(1,array_map(fn(object $part) : int => $part->channel_id,$parts->getArrayCopy()),true));
		$handler->stop();
		$count = count($requests);
		delay(0.3);
		same($count,count($requests));
		same(array(),$driver->calls());
		same(array(),$dc->violations);
	endforeach;
});

test('call : the updates of other calls leave a handler untouched',function() : void {
	$driver = driver(telegram(),BOB);
	$driver->create(p2p : true);
	$handler = $driver->createUpdateHandler();
	$handler->calls[BOB] = $driver->client->inputPhoneCall(id : 777,access_hash : 11);
	$discarded = fn(int $id) : object => Schema::create('updatePhoneCall',['phone_call'=>Schema::create('phoneCallDiscarded',['id'=>$id])]);
	$handler->handlePhoneCall($discarded(778));
	$handler->handlePhoneCall(Schema::create('updatePhoneCall',['phone_call'=>Schema::create('phoneCallWaiting',['id'=>779,'access_hash'=>33,'date'=>time(),'admin_id'=>ALICE,'participant_id'=>3003,'protocol'=>$driver->get_protocol()])]));
	$driver->client->handler->broadcastUpdate(Schema::create('updatePhoneCallSignalingData',['phone_call_id'=>778,'data'=>random_bytes(16)]));
	delay(0.05);
	same(array(BOB),array_keys($handler->calls));
	same(1,count($driver->calls()));
	same(2,count(array_filter(inside($driver->client->handler,'handlers',\Tak\Liveproto\Handlers\Updates::class),fn(array $handler) : bool => in_array($handler['name'],array('handlePhoneCall','handleSignalingData'),true))));
	$handler->handlePhoneCall($discarded(777));
	same(array(),$handler->calls);
	same(array(),$driver->calls());
	same(null,inside($driver,'cancel',\Tak\Tgcalls\Wrapper::class));
	$handler->stop();
});

?>