<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Tests;

use TgCalls\DhConfig;

use TgCalls\CallType;

use TgCalls\ErrorCode;

use TgCalls\StreamMode;

use TgCalls\MediaSource;

use TgCalls\StreamStatus;

use TgCalls\ConnectionMode;

use TgCalls\ConnectionState;

use TgCalls\AudioDescription;

use TgCalls\MediaDescription;

use TgCalls\MediaSegmentStatus;

use TgCalls\MediaSegmentQuality;

use TgcallsClient;

use TgcallsEvents;

test('extension : the version , the protocol and the enums follow ntgcalls',function() : void {
	same('0.1.0',PHP_TGCALLS_VERSION);
	truthy(version_compare(tgcalls_get_version(),'3.0.0','>='),'The linked ntgcalls is older than 3.0.0');
	same('pong',tgcalls_ping());
	$protocol = tgcalls_get_protocol();
	same(array('min_layer','max_layer','udp_p2p','udp_reflector','library_versions'),array_keys($protocol));
	truthy($protocol['max_layer'] >= $protocol['min_layer'] and $protocol['min_layer'] >= 65);
	truthy(count($protocol['library_versions']) > 0);
	$names = fn(string $enum) : array => array_map(fn(object $case) : string => $case->name,$enum::cases());
	same(array('CONNECTING','CONNECTED','FAILED','TIMEOUT','CLOSED'),$names(ConnectionState::class));
	same(array('NOT_READY','RESYNC_NEEDED','DOWNLOADING','SUCCESS'),$names(MediaSegmentStatus::class));
	same(array('NONE','THUMBNAIL','MEDIUM','FULL'),$names(MediaSegmentQuality::class));
	same(array('ACTIVE','PAUSED','IDLING'),$names(StreamStatus::class));
	same(array('GROUP','OUTGOING','INCOMING','P2P','CONFERENCE'),$names(CallType::class));
	same(array(1,2,3,4,5,6),array_map(fn(object $case) : int => $case->value,MediaSource::cases()));
	same(-201,ErrorCode::CONNECTION_NOT_FOUND->value);
});

test('extension : a group call is created , configured and stopped',function() : void {
	$tgcalls = new TgcallsClient(-1001234567890);
	$params = json_decode($tgcalls->create(),true,flags : JSON_THROW_ON_ERROR);
	truthy(isset($params['ufrag'],$params['pwd'],$params['fingerprints'],$params['ssrc']));
	same(CallType::GROUP,$tgcalls->call_type());
	same(ConnectionMode::NONE,$tgcalls->connection_mode());
	same(array(-1001234567890),array_map(fn(object $call) : int => $call->chat_id,$tgcalls->calls()));
	$audio = new AudioDescription(media_source : MediaSource::FILE,input : audio(),sample_rate : 48000,channel_count : 2);
	same(true,$tgcalls->set_stream(StreamMode::CAPTURE,new MediaDescription(microphone : $audio)));
	$state = $tgcalls->state();
	same(array(false,true,true),array($state->muted,$state->video_stopped,$state->presentation_stopped));
	same(true,$tgcalls->mute());
	same(false,$tgcalls->mute());
	same(true,$tgcalls->state()->muted);
	same(true,$tgcalls->unmute());
	same(true,$tgcalls->pause());
	same(true,$tgcalls->resume());
	same(0,$tgcalls->time(StreamMode::CAPTURE));
	truthy($tgcalls->cpu() >= -1);
	same(true,$tgcalls->stop());
	same(array(),$tgcalls->calls());
});

test('extension : the errors of ntgcalls become exceptions with their code',function() : void {
	$tgcalls = new TgcallsClient(1);
	same(ErrorCode::CONNECTION_NOT_FOUND->value,throws(\Exception::class,fn() : bool => $tgcalls->mute(),'ntg_mute')->getCode());
	same(ErrorCode::CONNECTION_NOT_FOUND->value,throws(\Exception::class,fn() : object => $tgcalls->state())->getCode());
	$tgcalls->create();
	same(ErrorCode::CONNECTION_ERROR->value,throws(\Exception::class,fn() : string => $tgcalls->create(),'ntg_create_call')->getCode());
	truthy(throws(\Exception::class,fn() : bool => $tgcalls->connect('{'))->getCode() < 0);
	same(ErrorCode::FILE_ERROR->value,throws(\Exception::class,fn() : bool => $tgcalls->set_stream(StreamMode::CAPTURE,new MediaDescription(microphone : new AudioDescription(media_source : MediaSource::FILE,input : '/nonexistent/phptgcalls.raw',sample_rate : 48000,channel_count : 2))))->getCode());
	throws(\Throwable::class,fn() : bool => $tgcalls->connect('{}'.chr(0)));
});

test('extension : two private calls agree on the key and the emojis',function() : void {
	$caller = new TgcallsClient(2002);
	$callee = new TgcallsClient(1001);
	same(strval(null),$caller->create(p2p : true));
	same(strval(null),$callee->create(p2p : true));
	same(CallType::P2P,$caller->call_type());
	$config = fn() : object => new DhConfig(g : 3,p : hex2bin(Suite::PRIME),random : random_bytes(256));
	$g_a_hash = $caller->init_exchange($config());
	same(32,strlen($g_a_hash));
	$g_b = $callee->init_exchange($config(),$g_a_hash);
	same(256,strlen($g_b));
	$auth = $caller->exchange_keys($g_b);
	same(256,strlen($auth->g_a_or_b));
	same($auth->key_fingerprint,$callee->exchange_keys($auth->g_a_or_b,$auth->key_fingerprint)->key_fingerprint);
	same($caller->emojis_fingerprint(),$callee->emojis_fingerprint());
	same(4,mb_strlen(preg_replace('~\x{fe0f}~u',strval(null),$caller->emojis_fingerprint())));
	$stranger = new TgcallsClient(3003);
	$stranger->create(p2p : true);
	$stranger->init_exchange($config(),$g_a_hash);
	throws(\Exception::class,fn() : object => $stranger->exchange_keys($auth->g_a_or_b,$auth->key_fingerprint + 1));
});

test('extension : the events of an instance arrive framed on its descriptor',function() : void {
	$tgcalls = new TgcallsClient(-1009876543210);
	$events = new TgcallsEvents($tgcalls);
	same(0,$events->enable_upgrade_updates());
	$stream = fopen('php://fd/'.$events->get_fd(),'r');
	stream_set_blocking($stream,false);
	$tgcalls->create();
	$tgcalls->set_stream(StreamMode::CAPTURE,new MediaDescription(microphone : new AudioDescription(media_source : MediaSource::FILE,input : audio(),sample_rate : 48000,channel_count : 2)));
	$tgcalls->mute();
	$bytes = strval(null);
	eventually(function() use($stream,& $bytes) : bool {
		$bytes .= strval(fread($stream,8192));
		return strlen($bytes) >= 18;
	});
	same(packet(2,-1009876543210,str_repeat(chr(1),5)),substr($bytes,-18));
	fclose($stream);
	$tgcalls->stop();
});

?>