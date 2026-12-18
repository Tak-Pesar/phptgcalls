<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Parsers;

use Tak\Tgcalls\Event;

use TgCalls\StreamType;

use TgCalls\StreamDevice;

class Stream {
	public int $chat_id;
	public StreamType $type;
	public StreamDevice $device;

	public const Event TYPE = Event::Stream;

	public function __construct(string $data,int $offset = 0){
		$result = unpack('Pchat_id/ltype/ldevice',$data,$offset);
		$this->chat_id = $result['chat_id'];
		$this->type = StreamType::cases()[$result['type']];
		$this->device = StreamDevice::cases()[$result['device']];
	}
}

?>