<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Tests;

use Tak\Tgcalls\Driver;

use Tak\Tgcalls\Event;

use Tak\Tgcalls\Parsers;

use TgCalls\StreamMode;

use TgCalls\StreamType;

use TgCalls\StreamDevice;

use TgCalls\StreamStatus;

use TgCalls\ConnectionKind;

use TgCalls\ConnectionState;

use TgCalls\MediaSegmentQuality;

use function Tak\Asyncio\delay;

function detached() : Driver {
	return new \ReflectionClass(Driver::class)->newInstanceWithoutConstructor();
}

function samples() : array {
	return array(
		'stream'=>array(packet(1,-1001,pack('ll',1,2)),array('chat_id'=>-1001,'type'=>StreamType::VIDEO,'device'=>StreamDevice::CAMERA)),
		'upgrade'=>array(packet(2,5,chr(1).chr(0).chr(1).chr(0).chr(1)),array('chat_id'=>5,'muted'=>true,'video_paused'=>false,'video_stopped'=>true,'presentation_paused'=>false,'presentation_stopped'=>true)),
		'connection'=>array(packet(3,7,pack('ll',1,4)),array('chat_id'=>7,'kind'=>ConnectionKind::PRESENTATION,'state'=>ConnectionState::CLOSED)),
		'signaling'=>array(packet(4,PHP_INT_MAX,pack('V',5).'0'.chr(0).'abc'),array('chat_id'=>PHP_INT_MAX,'data'=>'0'.chr(0).'abc')),
		'frame'=>array(packet(5,-9,pack('llPV',1,3,0xfffffffe,6).'pixels'.pack('PvvvP',1234567890123,1280,720,270,3)),array('chat_id'=>-9,'mode'=>StreamMode::PLAYBACK,'device'=>StreamDevice::SCREEN,'ssrc'=>0xfffffffe,'frame_data'=>'pixels','timestamp'=>1234567890123,'width'=>1280,'height'=>720,'rotation'=>270,'count'=>3)),
		'remote_source'=>array(packet(6,11,pack('Vll',0xdeadbeef,2,2)),array('chat_id'=>11,'ssrc'=>0xdeadbeef,'state'=>StreamStatus::IDLING,'device'=>StreamDevice::CAMERA)),
		'broadcast_timestamp'=>array(packet(7,PHP_INT_MIN),array('chat_id'=>PHP_INT_MIN)),
		'broadcast_part'=>array(packet(8,-1002,pack('PllPCll',42,3,-1,1700000000000,1,2,3)),array('chat_id'=>-1002,'segment_id'=>42,'part_id'=>3,'limit'=>-1,'timestamp'=>1700000000000,'quality_update'=>true,'channel_id'=>2,'quality'=>MediaSegmentQuality::FULL)),
		'emojis'=>array(packet(9,13,pack('V',16).'😀😁😂🤣'),array('chat_id'=>13,'emojis'=>'😀😁😂🤣')),
		'participants'=>array(packet(10,-1003,pack('VVVV',3,1,0xffffffff,7)),array('chat_id'=>-1003,'ssrcs'=>array(1,0xffffffff,7))),
		'outbound_block'=>array(packet(11,-1004,pack('V',3).chr(0).chr(255).chr(0)),array('chat_id'=>-1004,'block'=>chr(0).chr(255).chr(0))),
		'subchain_request'=>array(packet(12,-1005,pack('lll',1,250,-1)),array('chat_id'=>-1005,'subchain'=>1,'height'=>250,'limit'=>-1))
	);
}

test('parser : every event has a parser that reads its packet',function() : void {
	$samples = samples();
	same(array_map(fn(Event $event) : string => $event->value,Event::cases()),array_keys($samples));
	foreach($samples as $name => list($bytes,$expected)):
		$class = 'Tak\\Tgcalls\\Parsers\\'.str_replace('_',strval(null),ucwords($name,'_'));
		$update = new $class($bytes,5);
		same(Event::from($name),$update::TYPE);
		same($expected,get_object_vars($update),'The '.$name.' packet was not parsed correctly');
		same($expected,get_object_vars(new $class(random_bytes(3).$bytes.random_bytes(3),8)),'The '.$name.' parser ignores its offset');
	endforeach;
	same(array('chat_id'=>1,'ssrcs'=>array()),get_object_vars(new Parsers\Participants(packet(10,1,pack('V',0)),5)));
	same(strval(null),new Parsers\Signaling(packet(4,1,pack('V',0)),5)->data);
});

test('parser : the stream is cut into packets however it is chunked',function() : void {
	$samples = samples();
	$stream = implode(array_column($samples,0));
	$expected = array_map(fn(array $sample) : array => $sample[1],array_values($samples));
	foreach(array(strlen($stream),1,2,3,5,7,13,64) as $size):
		$driver = detached();
		$received = collect($driver,...Event::cases());
		foreach(str_split($stream,$size) as $chunk):
			feed($driver,$chunk);
		endforeach;
		eventually(fn() : bool => count($received) === count($expected));
		same($expected,array_map(get_object_vars(...),$received->getArrayCopy()),'The stream was not parsed in chunks of '.$size.' bytes');
		same(strval(null),inside($driver,'buffer',\Tak\Tgcalls\Wrapper::class));
	endforeach;
});

test('parser : a large frame split over many reads is delivered once and intact',function() : void {
	$pixels = random_bytes(1280 * 720 * 3 >> 1);
	$frame = packet(5,-1001,pack('llPV',1,2,77,strlen($pixels)).$pixels.pack('PvvvP',99,1280,720,0,1));
	$driver = detached();
	$received = collect($driver,Event::Frame,Event::Stream);
	foreach(str_split($frame.packet(1,-1001,pack('ll',0,0)).$frame,65536) as $chunk):
		feed($driver,$chunk);
	endforeach;
	eventually(fn() : bool => count($received) === 3);
	same(array(Event::Frame,Event::Stream,Event::Frame),array_map(fn(object $update) : Event => $update::TYPE,$received->getArrayCopy()));
	same(hash('sha256',$pixels),hash('sha256',$received[0]->frame_data));
	same(hash('sha256',$pixels),hash('sha256',$received[2]->frame_data));
	same(array(1280,720,99),array($received[2]->width,$received[2]->height,$received[2]->timestamp));
});

test('parser : unknown and broken packets do not stall the stream',function() : void {
	$driver = detached();
	$received = collect($driver,...Event::cases());
	feed($driver,packet(99,1,'future'));
	feed($driver,pack('V',3).'abc');
	feed($driver,pack('V',0));
	feed($driver,packet(7,21));
	feed($driver,packet(3,22,pack('ll',0,99)).packet(7,23));
	feed($driver,packet(7,24));
	eventually(fn() : bool => count($received) === 3);
	same(array(21,23,24),array_map(fn(object $update) : int => $update->chat_id,$received->getArrayCopy()));
	same(strval(null),inside($driver,'buffer',\Tak\Tgcalls\Wrapper::class));
});

test('parser : listeners do not block or break each other and a closed driver drops them',function() : void {
	$driver = detached();
	$order = new \ArrayObject();
	$driver->on(Event::BroadcastTimestamp,function(object $update) use($order) : void {
		delay(0.02 * (3 - $update->chat_id));
		$order->append($update->chat_id);
	});
	$driver->on(Event::BroadcastTimestamp,fn(object $update) : never => throw new \RuntimeException('A listener failed'));
	$driver->on(Event::BroadcastTimestamp,function(object $update) use($order) : void {
		$order->append(-$update->chat_id);
	});
	feed($driver,packet(7,1).packet(7,2));
	$driver->close();
	feed($driver,packet(7,3));
	eventually(fn() : bool => count($order) === 4);
	same(array(-1,-2,2,1),$order->getArrayCopy());
});

?>