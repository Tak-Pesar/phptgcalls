<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Parsers;

use Tak\Tgcalls\Event;

class Upgrade {
	public int $chat_id;
	public bool $muted;
	public bool $video_paused;
	public bool $video_stopped;
	public bool $presentation_paused;
	public bool $presentation_stopped;

	public const Event TYPE = Event::Upgrade;

	public function __construct(string $data,int $offset = 0){
		$result = unpack('Pchat_id/Cmuted/Cvideo_paused/Cvideo_stopped/Cpresentation_paused/Cpresentation_stopped',$data,$offset);
		$this->chat_id = $result['chat_id'];
		$this->muted = boolval($result['muted']);
		$this->video_paused = boolval($result['video_paused']);
		$this->video_stopped = boolval($result['video_stopped']);
		$this->presentation_paused = boolval($result['presentation_paused']);
		$this->presentation_stopped = boolval($result['presentation_stopped']);
	}
}

?>