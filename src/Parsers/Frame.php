<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Parsers;

use Tak\Tgcalls\Event;

use TgCalls\StreamMode;

use TgCalls\StreamDevice;

class Frame {
	public int $chat_id;
	public StreamMode $mode;
	public StreamDevice $device;
	public int $ssrc;
	public string $frame_data;
	public int $timestamp;
	public int $width;
	public int $height;
	public int $rotation;
	public int $count;

	public const Event TYPE = Event::Frame;

	public function __construct(string $data,int $offset = 0){
		$result = unpack('Pchat_id/lmode/ldevice/Pssrc/Vlength',$data,$offset);
		$this->chat_id = $result['chat_id'];
		$this->mode = StreamMode::cases()[$result['mode']];
		$this->device = StreamDevice::cases()[$result['device']];
		$this->ssrc = $result['ssrc'];
		$offset += 8 + 4 + 4 + 8 + 4;
		$this->frame_data = substr($data,$offset,$result['length']);
		$result = unpack('Ptimestamp/vwidth/vheight/vrotation/Pcount',$data,$offset + $result['length']);
		$this->timestamp = $result['timestamp'];
		$this->width = $result['width'];
		$this->height = $result['height'];
		$this->rotation = $result['rotation'];
		$this->count = $result['count'];
	}
}

?>