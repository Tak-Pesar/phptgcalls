<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Parsers;

use Tak\Tgcalls\Event;

use TgCalls\ConnectionKind;

use TgCalls\ConnectionState;

class Connection {
	public int $chat_id;
	public ConnectionKind $kind;
	public ConnectionState $state;

	public const Event TYPE = Event::Connection;

	public function __construct(string $data,int $offset = 0){
		$result = unpack('Pchat_id/lkind/lstate',$data,$offset);
		$this->chat_id = $result['chat_id'];
		$this->kind = ConnectionKind::cases()[$result['kind']];
		$this->state = ConnectionState::cases()[$result['state']];
	}
}

?>