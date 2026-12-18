<?php

function tgcalls_get_protocol() : array {}

function tgcalls_get_media_devices() : array {}

function tgcalls_get_version() : string {}

function tgcalls_ping() : string {}

function tgcalls_enable_glib_loop(bool $enable) : bool {}

function tgcalls_set_log_level(int $mask) : void {}

class TgcallsClient {
	public function __construct(int $peer_id){}

	public function create(bool $p2p = false) : string {}

	public function set_stream(TgCalls\StreamMode $stream_mode,TgCalls\MediaDescription $desc) : bool {}

	public function connect(string $params_json,bool $presentation = false) : bool {}

	public function init_exchange(TgCalls\DhConfig $dh_config,? string $g_a_hash = null) : string {}

	public function exchange_keys(string $g_a_or_b,? int $fingerprint = null) : TgCalls\AuthParams {}

	public function skip_exchange(string $encryption_key,bool $is_outgoing) : bool {}

	public function connect_peer(array $servers,array $protocol_versions,bool $p2p_allowed,? string $custom_parameters = null) : bool {}

	public function send_signaling_data(string $data) : bool {}

	public function init_presentation() : string {}

	public function add_incoming_video(string $endpoint,array $ssrc_groups,int $user_id = 0) : int {}

	public function remove_incoming_video(string $endpoint) : bool {}

	public function update_audio_ssrc_mappings(array $mappings) : bool {}

	public function init_conference(int $user_id,? string $last_block = null) : TgCalls\ConferenceJoinParams {}

	public function apply_blocks(int $subchain,int $next_offset,array $blocks,bool $from_short_poll = false) : bool {}

	public function finish_subchain_request(int $subchain) : bool {}

	public function send_external_frame(TgCalls\StreamDevice $device,string $frame,TgCalls\FrameData $frame_data) : bool {}

	public function send_broadcast_timestamp(int $timestamp) : bool {}

	public function send_broadcast_part(int $segment_id,int $part_id,TgCalls\MediaSegmentStatus $status,bool $quality_update,string $frame) : bool {}

	public function stop(bool $presentation = false) : bool {}

	public function pause() : bool {}

	public function resume() : bool {}

	public function mute() : bool {}

	public function unmute() : bool {}

	public function cpu() : float {}

	public function connection_mode() : TgCalls\ConnectionMode {}

	public function call_type() : TgCalls\CallType {}

	public function emojis_fingerprint() : string {}

	public function calls() : array {}

	public function time(TgCalls\StreamMode $stream_mode) : int {}

	public function state() : TgCalls\MediaState {}
}

class TgcallsEvents {
	public function __construct(TgcallsClient $client){}

	public function enable_stream_updates() : int {}

	public function enable_upgrade_updates() : int {}

	public function enable_connection_updates() : int {}

	public function enable_signaling_updates() : int {}

	public function enable_frame_updates() : int {}

	public function enable_remote_source_updates() : int {}

	public function enable_broadcast_timestamp_updates() : int {}

	public function enable_broadcast_part_updates() : int {}

	public function enable_emojis_updates() : int {}

	public function enable_participants_updates() : int {}

	public function enable_outbound_block_updates() : int {}

	public function enable_subchain_request_updates() : int {}

	public function get_fd() : int {}
}

?>