<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Parsers;

use Tak\Tgcalls\Event;

class Participants {
	public int $chat_id;
	public array $ssrcs;

	public const Event TYPE = Event::Participants;

	public function __construct(string $data,int $offset = 0){
		$result = unpack('Pchat_id/Vcount',$data,$offset);
		$this->chat_id = $result['chat_id'];
		$this->ssrcs = $result['count'] > 0 ? array_values(unpack('V'.$result['count'],$data,$offset + 8 + 4)) : array();
	}
}

?>