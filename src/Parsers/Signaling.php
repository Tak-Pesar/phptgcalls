<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Parsers;

use Tak\Tgcalls\Event;

class Signaling {
	public int $chat_id;
	public string $data;

	public const Event TYPE = Event::Signaling;

	public function __construct(string $data,int $offset = 0){
		$result = unpack('Pchat_id/Vlength',$data,$offset);
		$this->chat_id = $result['chat_id'];
		$this->data = substr($data,$offset + 8 + 4,$result['length']);
	}
}

?>