<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Parsers;

use Tak\Tgcalls\Event;

use TgCalls\StreamStatus;

use TgCalls\StreamDevice;

class RemoteSource {
	public int $chat_id;
	public int $ssrc;
	public StreamStatus $state;
	public StreamDevice $device;

	public const Event TYPE = Event::RemoteSource;

	public function __construct(string $data,int $offset = 0){
		$result = unpack('Pchat_id/Vssrc/lstate/ldevice',$data,$offset);
		$this->chat_id = $result['chat_id'];
		$this->ssrc = $result['ssrc'];
		$this->state = StreamStatus::cases()[$result['state']];
		$this->device = StreamDevice::cases()[$result['device']];
	}
}

?>