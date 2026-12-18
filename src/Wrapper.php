<?php

declare(strict_types = 1);

namespace Tak\Tgcalls;

use Tak\Asyncio\Loop;

use TgcallsClient;

use TgcallsEvents;

use Closure;

use Stringable;

abstract class Wrapper implements Stringable {
	private ? Closure $cancel = null;
	private string $buffer = '';
	private int $fd;

	abstract protected function emit(Event $event,? object $struct = null) : void;

	public function __construct(public readonly TgcallsClient $tgcalls,private readonly TgcallsEvents $events,? array $enabledEvents){
		if(is_null($enabledEvents)):
			$enabledEvents = Event::cases();
		else:
			$enabledEvents = array_values(array_filter($enabledEvents,static fn(mixed $event) : bool => $event instanceof Event));
		endif;
		foreach($enabledEvents as $enabledEvent):
			call_user_func(array($events,'enable_'.$enabledEvent->value.'_updates'));
		endforeach;
		$this->fd = $this->events->get_fd();
		if($stream = @fopen('php://fd/'.$this->fd,'r+')):
			$readerId = $this->pipe($stream);
			$this->cancel = static function() use($stream,$readerId) : void {
				Loop::cancel($readerId);
				@fclose($stream);
			};
		else:
			throw new \RuntimeException('Failed to open stream');
		endif;
	}
	private function pipe(mixed $stream) : string {
		@stream_set_blocking($stream,false);
		return Loop::onReadable($stream,function(string $watcher,mixed $stream) : void {
			$bytes = stream_get_contents($stream);
			if(is_string($bytes) and strlen($bytes) > 0):
				$this->buffer .= $bytes;
				$this->parse();
			elseif(is_resource($stream) === false or feof($stream)):
				$this->close();
			endif;
		});
	}
	private function parse() : void {
		$offset = 0;
		$available = strlen($this->buffer);
		try {
			while($available - $offset >= 4):
				$length = unpack('V',$this->buffer,$offset)[1];
				if($available - $offset - 4 < $length):
					break;
				endif;
				$position = $offset + 4;
				$offset = $position + $length;
				if($length < 9):
					continue;
				endif;
				try {
					$update = match(ord($this->buffer[$position])){
						1 => new Parsers\Stream($this->buffer,$position + 1),
						2 => new Parsers\Upgrade($this->buffer,$position + 1),
						3 => new Parsers\Connection($this->buffer,$position + 1),
						4 => new Parsers\Signaling($this->buffer,$position + 1),
						5 => new Parsers\Frame($this->buffer,$position + 1),
						6 => new Parsers\RemoteSource($this->buffer,$position + 1),
						7 => new Parsers\BroadcastTimestamp($this->buffer,$position + 1),
						8 => new Parsers\BroadcastPart($this->buffer,$position + 1),
						9 => new Parsers\Emojis($this->buffer,$position + 1),
						10 => new Parsers\Participants($this->buffer,$position + 1),
						11 => new Parsers\OutboundBlock($this->buffer,$position + 1),
						12 => new Parsers\SubchainRequest($this->buffer,$position + 1),
						default => null
					};
				} catch(\Throwable $error){
					error_log($error->getMessage());
					continue;
				}
				if(is_null($update) === false):
					$this->emit($update::TYPE,$update);
				endif;
			endwhile;
		} finally {
			$this->buffer = substr($this->buffer,$offset);
		}
	}
	public function close() : void {
		if(is_null($this->cancel) === false):
			call_user_func($this->cancel);
			$this->cancel = null;
			$this->buffer = strval(null);
		endif;
	}
	public function __toString() : string {
		return strval($this->fd);
	}
	public function __destruct(){
		$this->close();
	}
}

?>