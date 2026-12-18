<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Tests;

use Tak\Tgcalls\Driver;

use Tak\Tgcalls\Event;

use Tak\Liveproto\Network\Client;

use Tak\Liveproto\Tl\Schema;

use Tak\Liveproto\Tests\MockDc;

use Tak\Liveproto\Tests\Suite as Network;

use Composer\InstalledVersions;

use function Tak\Asyncio\delay;

use function Tak\Liveproto\Tests\client;

final class Skipped extends \Exception {
}

final class Failed extends \Exception {
}

abstract class Suite {
	public const string PRIME = 'c71caeb9c6b1c9048e6c522f70f13f73980d40238e3e21c14934d037563d930f48198a0aa7c14058229493d22530f4dbfa336f6e0ac925139543aed44cce7c3720fd51f69458705ac68cd4fe6b6b13abdc9746512969328454f18faf8c595f642477fe96bb2a941d5bcd1d4ac8cc49880708fa9b378e3c4f3a9060bee67cf9a4a4a695811051907e162753b56b0f6b410dba74d8a84b2a14b3144e0ef1284754fd17ed950d5965b4b9dd46582db1178d169c6bc465b0d6ff9ca3928fef5b9ae4e418fc15e83ebea0f87fa9ff5eed70050ded2849f47bf959d956850ce929851f0d8115f635b105ee2e4e15d04b2454bf6f4fadf034b10403119cd8e3b92fcc5b';

	static public array $tests = array();
	static public int $assertions = 0;
	static public bool $verbose = false;
	static public array $opened = array();

	static public function cleanup() : void {
		foreach(array_reverse(self::$opened) as $resource):
			try {
				$resource->close();
			} catch(\Throwable){
			}
		endforeach;
		self::$opened = array();
		if(class_exists(Network::class,false)):
			Network::cleanup();
		endif;
	}
}

function test(string $name,callable $callback) : void {
	Suite::$tests[$name] = $callback;
}

function skip(string $reason) : never {
	throw new Skipped($reason);
}

function truthy(mixed $value,string $message = 'The value is not truthy') : void {
	Suite::$assertions++;
	$value || throw new Failed($message);
}

function same(mixed $expected,mixed $actual,string $message = 'The values are not identical') : void {
	Suite::$assertions++;
	if($expected !== $actual):
		throw new Failed($message.chr(10).'    expected : '.describe($expected).chr(10).'    actual   : '.describe($actual));
	endif;
}

function throws(string $class,callable $callback,? string $contains = null) : \Throwable {
	Suite::$assertions++;
	try {
		$callback();
	} catch(\Throwable $error){
		if($error instanceof $class === false):
			throw new Failed('Expected '.$class.' but '.get_class($error).' was thrown : '.$error->getMessage());
		elseif(is_null($contains) === false and str_contains($error->getMessage(),$contains) === false):
			throw new Failed('Expected the message of '.$class.' to contain `'.$contains.'` , got : '.$error->getMessage());
		endif;
		return $error;
	}
	throw new Failed('Expected '.$class.' but nothing was thrown');
}

function eventually(callable $condition,float $timeout = 5,string $message = 'The condition was not met in time') : void {
	Suite::$assertions++;
	$deadline = microtime(true) + $timeout;
	while(boolval($condition()) === false):
		if(microtime(true) >= $deadline):
			throw new Failed($message);
		endif;
		delay(0.01);
	endwhile;
}

function describe(mixed $value) : string {
	$text = (is_string($value) and preg_match('~[^\x20-\x7e]~',$value)) ? '0x'.bin2hex($value) : var_export($value,true);
	$text = preg_replace('~\s+~',chr(32),$text);
	return strlen($text) > 400 ? substr($text,0,400).' ...' : $text;
}

function inside(object $object,string $property,string $scope) : mixed {
	return \Closure::bind(fn() : mixed => $this->$property,$object,$scope)();
}

function packet(int $id,int $chat_id,string $payload = '') : string {
	$body = pack('CP',$id,$chat_id).$payload;
	return pack('V',strlen($body)).$body;
}

function feed(Driver $driver,string $bytes) : void {
	\Closure::bind(function() use($bytes) : void {
		$this->buffer .= $bytes;
		$this->parse();
	},$driver,\Tak\Tgcalls\Wrapper::class)();
}

function collect(Driver $driver,Event ...$events) : \ArrayObject {
	$received = new \ArrayObject();
	foreach($events as $event):
		$driver->on($event,function(object $update) use($received) : void {
			$received->append($update);
		});
	endforeach;
	return $received;
}

function audio(float $seconds = 1.0,bool $noise = false,int $rate = 48000,int $channels = 2) : string {
	$path = tempnam(sys_get_temp_dir(),'phptgcalls');
	$length = intval($seconds * $rate) * $channels * 2;
	file_put_contents($path,$noise ? random_bytes($length) : str_repeat(chr(0),$length));
	Suite::$opened []= new class($path){
		public function __construct(private readonly string $path){
		}
		public function close() : void {
			@unlink($this->path);
		}
	};
	return $path;
}

function telegram() : MockDc {
	if(class_exists(Schema::class) === false or class_exists(InstalledVersions::class) === false):
		skip('The installed LiveProto does not have the compiled schema runtime');
	endif;
	$support = realpath(strval(InstalledVersions::getInstallPath('taknone/liveproto'))).'/tests/Support.php';
	if(is_file($support) === false):
		skip('The installed LiveProto does not ship its mock data center');
	endif;
	require_once $support;
	Network::$verbose = Suite::$verbose;
	Network::prepare();
	$dc = new MockDc;
	$dc->handlers['messages.getDhConfig'] = fn() : object => Schema::create('messages.dhConfig',['g'=>3,'p'=>hex2bin(Suite::PRIME),'version'=>1,'random'=>random_bytes(256)]);
	return $dc;
}

function driver(MockDc $dc,int $chat_id,? array $enabledEvents = null) : Driver {
	$client = client($dc);
	$client->connect();
	$driver = new Driver(client : $client,chat_id : $chat_id,enabledEvents : $enabledEvents);
	Suite::$opened []= $driver;
	return $driver;
}

?>