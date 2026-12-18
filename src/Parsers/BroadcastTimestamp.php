<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Parsers;

use Tak\Tgcalls\Event;

class BroadcastTimestamp {
	public int $chat_id;

	public const Event TYPE = Event::BroadcastTimestamp;

	public function __construct(string $data,int $offset = 0){
		$result = unpack('Pchat_id',$data,$offset);
		$this->chat_id = $result['chat_id'];
	}
}

?>