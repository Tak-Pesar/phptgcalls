<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Parsers;

use Tak\Tgcalls\Event;

class SubchainRequest {
	public int $chat_id;
	public int $subchain;
	public int $height;
	public int $limit;

	public const Event TYPE = Event::SubchainRequest;

	public function __construct(string $data,int $offset = 0){
		$result = unpack('Pchat_id/lsubchain/lheight/llimit',$data,$offset);
		$this->chat_id = $result['chat_id'];
		$this->subchain = $result['subchain'];
		$this->height = $result['height'];
		$this->limit = $result['limit'];
	}
}

?>