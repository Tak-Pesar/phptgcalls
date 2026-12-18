<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Parsers;

use Tak\Tgcalls\Event;

use TgCalls\MediaSegmentQuality;

class BroadcastPart {
	public int $chat_id;
	public int $segment_id;
	public int $part_id;
	public int $limit;
	public int $timestamp;
	public bool $quality_update;
	public int $channel_id;
	public MediaSegmentQuality $quality;

	public const Event TYPE = Event::BroadcastPart;

	public function __construct(string $data,int $offset = 0){
		$result = unpack('Pchat_id/Psegment_id/lpart_id/llimit/Ptimestamp/Cquality_update/lchannel_id/lquality',$data,$offset);
		$this->chat_id = $result['chat_id'];
		$this->segment_id = $result['segment_id'];
		$this->part_id = $result['part_id'];
		$this->limit = $result['limit'];
		$this->timestamp = $result['timestamp'];
		$this->quality_update = boolval($result['quality_update']);
		$this->channel_id = $result['channel_id'];
		$this->quality = MediaSegmentQuality::cases()[$result['quality']];
	}
}

?>