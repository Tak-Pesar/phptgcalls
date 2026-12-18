<?php

declare(strict_types = 1);

namespace Tak\Tgcalls\Tests;

use Tak\Asyncio\Loop;

use Tak\Asyncio\TimeoutCancellation;

use function Tak\Asyncio\async;

error_reporting(E_ALL);

ini_set('display_errors','1');

ini_set('memory_limit','-1');

set_error_handler(fn(int $level,string $message,string $file,int $line) : bool => (error_reporting() & $level) ? throw new \ErrorException($message,0,$level,$file,$line) : false);

$options = array('extension'=>getenv('PHPTGCALLS_EXTENSION') ?: dirname(__DIR__).'/ext/target/release/libphptgcalls.so','timeout'=>'60','repeat'=>'1','stop'=>false,'list'=>false,'verbose'=>false,'help'=>false);

$filters = array();

foreach(array_slice($argv,1) as $argument):
	if(preg_match('/^--([a-z]+)(?:=(.*))?$/',$argument,$match) === 1 and array_key_exists($match[1],$options)):
		$options[$match[1]] = is_bool($options[$match[1]]) ? true : strval($match[2] ?? null);
	elseif(str_starts_with($argument,'--')):
		fwrite(STDERR,'The option '.$argument.' is not known , see --help'.PHP_EOL);
		exit(2);
	else:
		$filters []= $argument;
	endif;
endforeach;

if($options['help']):
	echo implode(PHP_EOL,array(
		'Usage : php tests/run.php [ options ] [ filter ... ]',
		strval(null),
		'  filter               only the tests whose name contains one of the filters',
		'  --extension=PATH     the phptgcalls extension to load when php does not load it itself',
		'  --timeout=SECONDS    the time limit of one test , 60 by default',
		'  --repeat=TIMES       run every selected test several times',
		'  --stop               stop after the first failure',
		'  --list               print the names of the selected tests',
		'  --verbose            print the log of the library and the trace of every failure',
		strval(null),
		'Everything runs offline , the calls go through the mock data center of the LiveProto tests on 127.0.0.1',
		'Set TLAUTOLOAD when the composer autoloader is not in vendor'
	)),PHP_EOL;
	exit(0);
endif;

if(extension_loaded('phptgcalls') === false):
	exec(escapeshellarg(PHP_BINARY).' -d extension='.escapeshellarg($options['extension']).' -r '.escapeshellarg('exit(extension_loaded("phptgcalls") ? 0 : 1);').' 2>&1',$output,$status);
	if($status !== 0):
		fwrite(STDERR,'The phptgcalls extension could not be loaded from '.$options['extension'].' , build it or pass --extension=/path/to/libphptgcalls.so'.PHP_EOL);
		exit(2);
	endif;
	$rest = array_values(array_filter(array_slice($argv,1),fn(string $argument) : bool => str_starts_with($argument,'--extension=') === false));
	$process = proc_open(array(PHP_BINARY,'-d','extension='.$options['extension'],__FILE__,...$rest),array(STDIN,STDOUT,STDERR),$pipes);
	exit(is_resource($process) ? proc_close($process) : 2);
endif;

$autoload = array_filter(array(getenv('TLAUTOLOAD') ?: null,dirname(__DIR__).'/vendor/autoload.php',dirname(__DIR__,3).'/autoload.php'),fn(? string $path) : bool => is_null($path) === false and is_file($path));

if(empty($autoload)):
	fwrite(STDERR,'The composer autoloader was not found , install the dependencies or set TLAUTOLOAD'.PHP_EOL);
	exit(2);
endif;

require current($autoload);

require __DIR__.DIRECTORY_SEPARATOR.'Support.php';

Suite::$verbose = $options['verbose'];

Suite::$verbose || ini_set('error_log',PHP_OS_FAMILY === 'Windows' ? 'NUL' : '/dev/null');

foreach(glob(__DIR__.DIRECTORY_SEPARATOR.'*Test.php') as $file):
	require $file;
endforeach;

$selected = array_filter(Suite::$tests,fn(string $name) : bool => empty($filters) or empty(array_filter($filters,fn(string $filter) : bool => stripos($name,$filter) !== false)) === false,ARRAY_FILTER_USE_KEY);

if($options['list']):
	echo implode(PHP_EOL,array_keys($selected)),PHP_EOL,PHP_EOL,count($selected),' tests',PHP_EOL;
	exit(0);
endif;

$counts = array('passed'=>0,'failed'=>0,'skipped'=>0);

$failures = array();

$started = hrtime(true);

$timeout = max(1,floatval($options['timeout']));

$runner = async(function() use($selected,$options,$timeout,& $counts,& $failures) : void {
	for($round = 1;$round <= max(1,intval($options['repeat']));$round++):
		foreach($selected as $name => $callback):
			$time = hrtime(true);
			try {
				async($callback)->await(new TimeoutCancellation($timeout));
				$status = 'passed';
				$detail = null;
			} catch(Skipped $error){
				$status = 'skipped';
				$detail = $error->getMessage();
			} catch(\Throwable $error){
				$status = 'failed';
				$frames = array_values(array_filter($error->getTrace(),fn(array $frame) : bool => str_ends_with($frame['file'] ?? strval(null),'Test.php')));
				$frame = $frames[0] ?? array('file'=>$error->getFile(),'line'=>$error->getLine());
				$detail = ($error instanceof Failed ? strval(null) : get_class($error).' : ').$error->getMessage().chr(10).'    at '.basename($frame['file']).chr(58).$frame['line'];
				if($options['verbose']):
					$detail .= chr(10).'    '.implode(chr(10).'    ',array_slice(explode(chr(10),$error->getTraceAsString()),0,8));
				endif;
				$failures []= $name;
			}
			Suite::cleanup();
			$counts[$status]++;
			printf('%-8s%s ( %.1f ms )'.PHP_EOL,$status,$name,(hrtime(true) - $time) / 1e6);
			if(is_null($detail) === false):
				echo str_repeat(chr(32),4),$detail,PHP_EOL;
			endif;
			if($status === 'failed' and $options['stop']):
				return;
			endif;
		endforeach;
	endfor;
});

Loop::run();

if($runner->isComplete() === false):
	$counts['failed']++;
	echo 'failed  The event loop stopped while a test was still waiting',PHP_EOL;
endif;

if(empty($failures) === false):
	echo PHP_EOL,'Failed tests :',PHP_EOL,implode(PHP_EOL,array_map(fn(string $name) : string => str_repeat(chr(32),4).$name,array_unique($failures))),PHP_EOL;
endif;

printf(PHP_EOL.'%s driver , PHP %s , phptgcalls %s , ntgcalls %s'.PHP_EOL.'%d passed , %d failed , %d skipped , %d assertions , %.2f s , %.1f MB'.PHP_EOL,Loop::name(),PHP_VERSION,PHP_TGCALLS_VERSION,tgcalls_get_version(),$counts['passed'],$counts['failed'],$counts['skipped'],Suite::$assertions,(hrtime(true) - $started) / 1e9,memory_get_peak_usage() / 1048576);

exit($counts['failed'] > 0 ? 1 : 0);

?>