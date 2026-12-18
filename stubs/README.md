## 📖 API Reference

### Global Functions

| Function | Return | Description |
|----------|--------|-------------|
| `tgcalls_get_protocol()` | `array` | Get protocol information |
| `tgcalls_get_media_devices()` | `array` | List available media devices |
| `tgcalls_get_version()` | `string` | NTgCalls version string |
| `tgcalls_ping()` | `string` | Check that NTgCalls answers |
| `tgcalls_enable_glib_loop(bool)` | `bool` | Toggle GLib event loop |
| `tgcalls_set_log_level(int)` | `void` | Set log verbosity mask |

---

### TgcallsClient

| Method | Return | Description |
|--------|--------|-------------|
| `__construct(int $peer_id)` | — | Initialize client for a Telegram peer |
| `create(bool $p2p)` | `string` | Generate call parameters JSON |
| `connect(string $params_json, bool $presentation)` | `bool` | Connect to call with params |
| `set_stream(StreamMode $mode, MediaDescription $desc)` | `bool` | Start streaming media |
| `init_exchange(DhConfig $dh, ?string $g_a_hash)` | `string` | Init DH key exchange |
| `exchange_keys(string $g_a_or_b, ?int $fingerprint)` | `AuthParams` | Complete key exchange |
| `skip_exchange(string $key, bool $outgoing)` | `bool` | Skip exchange with known key |
| `connect_peer(array $servers, array $versions, bool $p2p, ?string $custom_parameters)` | `bool` | Connect to peer servers |
| `send_signaling_data(string $data)` | `bool` | Send signaling data |
| `init_presentation()` | `string` | Initialize screen sharing |
| `add_incoming_video(string $endpoint, array $ssrc, int $user_id)` | `int` | Add incoming video stream |
| `remove_incoming_video(string $endpoint)` | `bool` | Remove incoming video |
| `update_audio_ssrc_mappings(array $mappings)` | `bool` | Map audio sources to users |
| `init_conference(int $user_id, ?string $last_block)` | `ConferenceJoinParams` | Join an encrypted conference call |
| `apply_blocks(int $subchain, int $next_offset, array $blocks, bool $from_short_poll)` | `bool` | Apply conference chain blocks |
| `finish_subchain_request(int $subchain)` | `bool` | Finish a conference subchain request |
| `send_external_frame(StreamDevice $device, string $frame, FrameData $data)` | `bool` | Send raw audio/video frame |
| `send_broadcast_timestamp(int $ts)` | `bool` | Send broadcast timestamp |
| `send_broadcast_part(int $seg, int $part, MediaSegmentStatus $status, bool $quality, string $frame)` | `bool` | Send broadcast segment |
| `stop(bool $presentation)` | `bool` | Stop the call |
| `pause()` | `bool` | Pause media stream |
| `resume()` | `bool` | Resume media stream |
| `mute()` | `bool` | Mute microphone |
| `unmute()` | `bool` | Unmute microphone |
| `cpu()` | `float` | Get CPU usage |
| `connection_mode()` | `ConnectionMode` | Get current connection mode |
| `call_type()` | `CallType` | Get the type of the call |
| `emojis_fingerprint()` | `string` | Get the emojis of the encryption key |
| `calls()` | `array` | List active calls |
| `time(StreamMode $stream_mode)` | `int` | Get stream time position |
| `state()` | `MediaState` | Get current media state |

---

### TgcallsEvents

| Method | Return | Description |
|--------|--------|-------------|
| `__construct(TgcallsClient $client)` | — | Bind events to a client |
| `enable_stream_updates()` | `int` | Enable stream state events |
| `enable_upgrade_updates()` | `int` | Enable connection upgrade events |
| `enable_connection_updates()` | `int` | Enable connection state events |
| `enable_signaling_updates()` | `int` | Enable signaling data events |
| `enable_frame_updates()` | `int` | Enable video frame events |
| `enable_remote_source_updates()` | `int` | Enable remote source events |
| `enable_broadcast_timestamp_updates()` | `int` | Enable broadcast timestamp events |
| `enable_broadcast_part_updates()` | `int` | Enable broadcast part events |
| `enable_emojis_updates()` | `int` | Enable key emojis events |
| `enable_participants_updates()` | `int` | Enable participants request events |
| `enable_outbound_block_updates()` | `int` | Enable conference outbound block events |
| `enable_subchain_request_updates()` | `int` | Enable conference subchain request events |
| `get_fd()` | `int` | Get event file descriptor (for async I/O) |

---

### Core Data Classes

| Class | Description | Key Arguments/Properties |
| :--- | :---: | ---: |
| `TgCalls\NetworkInfo` | Contains status information about the current P2P/RTC connection. | `kind` (ConnectionKind), `state` (ConnectionState) |
| `TgCalls\AudioDescription` | Configures audio streams (microphone/speaker). | `media_source`, `input` (path/dev), `sample_rate`, `channel_count`, `keep_open` |
| `TgCalls\VideoDescription` | Configures video streams (camera/screen). | `media_source`, `input`, `width`, `height`, `fps`, `keep_open` |
| `TgCalls\MediaDescription` | Container holding all active audio/video stream configurations. | `microphone`, `speaker`, `camera`, `screen` (all optional objects) |
| `TgCalls\CallInfo` | Provides high-level status for a specific group call. | `chat_id`, `capture` (status), `playback` (status) |
| `TgCalls\MediaState` | Represents the current muting and pause state of a session. | `muted`, `video_paused`, `video_stopped`, `presentation_paused`, `presentation_stopped` |
| `TgCalls\RtcServer` | Configuration for STUN/TURN servers used in connection establishment. | `id`, `ipv4`, `ipv6`, `port`, `turn`, `stun`, `tcp`, `username`, `password`, `peer_tag` |
| `TgCalls\Protocol` | Details about the supported protocol versions and UDP capabilities. | `min_layer`, `max_layer`, `udp_p2p`, `udp_reflector`, `library_versions` |
| `TgCalls\DhConfig` | Diffie-Hellman key exchange parameters for secure communication. | `g`, `p` (binary), `random` (binary) |
| `TgCalls\FrameData` | Metadata associated with a video or audio frame. | `absolute_capture_timestamp_ms`, `width`, `height`, `rotation` |
| `TgCalls\RemoteSource` | Describes a source received from a remote participant. | `ssrc`, `state`, `device` |
| `TgCalls\SsrcGroup` | Groups of Synchronization Source identifiers for media tracks. | `semantics`, `ssrcs` (array of IDs) |
| `TgCalls\SsrcMapping` | Binds an audio source to the user it belongs to. | `user_id`, `ssrc` |
| `TgCalls\DeviceInfo` | Metadata for identified hardware media devices. | `name`, `metadata` |
| `TgCalls\MediaDevices` | A collection of all detected hardware devices. | `microphone`, `speaker`, `camera`, `screen` (arrays of `DeviceInfo`) |
| `TgCalls\Frame` | Represents a raw data frame in the stream. | `ssrc`, `data` (binary), `frame_data` (`FrameData` object) |
| `TgCalls\SegmentPartRequest` | Requests a specific segment/part of a broadcast. | `segment_id`, `part_id`, `limit`, `timestamp`, `quality_update`, `channel_id`, `quality` |
| `TgCalls\AuthParams` | Authentication parameters for key exchange. | `g_a_or_b` (binary), `key_fingerprint` |
| `TgCalls\ConferenceJoinParams` | Parameters to join an encrypted conference call. | `payload`, `public_key` (binary), `block` (binary) |
| `TgCalls\LogMessage` | Structured log output from the C++ core. | `level`, `source`, `file`, `line`, `message` |

---

### Enumerations (`TgCalls`)

These enums are used throughout the classes above to control behavior  :

* **`ErrorCode`** : Covers `NTG_ERR_...` codes (Connection, Crypto, Signaling, FFMPEG, MediaDevice, WebRTC, etc.) , it is the code of the thrown exception
* **`MediaSource`** : Stream origins : `FILE`, `SHELL`, `FFMPEG`, `DEVICE`, `DESKTOP`, `EXTERNAL`
* **`StreamDevice`** : Specifies `MICROPHONE`, `SPEAKER`, `CAMERA`, or `SCREEN`
* **`StreamMode`** : Either `CAPTURE` (sending) or `PLAYBACK` (receiving)
* **`StreamType`** : `AUDIO` or `VIDEO`
* **`StreamStatus`** : `ACTIVE`, `PAUSED`, or `IDLING`
* **`ConnectionState`** : `CONNECTING`, `CONNECTED`, `FAILED`, `TIMEOUT`, `CLOSED`
* **`ConnectionKind`** : `NORMAL` or `PRESENTATION`
* **`CallType`** : `GROUP`, `OUTGOING`, `INCOMING`, `P2P`, or `CONFERENCE`
* **`MediaSegmentQuality`** : `NONE`, `THUMBNAIL`, `MEDIUM`, or `FULL`
* **`MediaSegmentStatus`** : `NOT_READY`, `RESYNC_NEEDED`, `DOWNLOADING`, or `SUCCESS`
* **`ConnectionMode`** : `NONE`, `RTC`, `STREAM`, or `RTMP`
* **`LogLevel`** : `DEBUG`, `INFO`, `WARNING`, `ERROR`
* **`LogSource`** : `WEBRTC_LOG` or `SELF_LOG`

---

> [!TIP]
> The Rust bridge uses `ext-php-rs` to map these structs to native PHP objects that own their data. Binary fields ( like `p` , `random` , `peer_tag` or `data` ) are exposed through `getter` methods that return native PHP strings, and the raw structs of NTgCalls only live for the duration of one call into the library, so nothing has to be freed by hand

---

### Events ( `Tak\Tgcalls\Event` )

Every event travels from the Rust bridge to PHP as one length-prefixed packet on the file descriptor of `TgcallsEvents` and is turned into an object of `Tak\Tgcalls\Parsers`

| Event | Parser | Properties |
| :--- | :---: | ---: |
| `Stream` | `Parsers\Stream` | `chat_id`, `type`, `device` |
| `Upgrade` | `Parsers\Upgrade` | `chat_id`, `muted`, `video_paused`, `video_stopped`, `presentation_paused`, `presentation_stopped` |
| `Connection` | `Parsers\Connection` | `chat_id`, `kind`, `state` |
| `Signaling` | `Parsers\Signaling` | `chat_id`, `data` (binary) |
| `Frame` | `Parsers\Frame` | `chat_id`, `mode`, `device`, `ssrc`, `frame_data` (binary), `timestamp`, `width`, `height`, `rotation`, `count` |
| `RemoteSource` | `Parsers\RemoteSource` | `chat_id`, `ssrc`, `state`, `device` |
| `BroadcastTimestamp` | `Parsers\BroadcastTimestamp` | `chat_id` |
| `BroadcastPart` | `Parsers\BroadcastPart` | `chat_id`, `segment_id`, `part_id`, `limit`, `timestamp`, `quality_update`, `channel_id`, `quality` |
| `Emojis` | `Parsers\Emojis` | `chat_id`, `emojis` |
| `Participants` | `Parsers\Participants` | `chat_id`, `ssrcs` (array of IDs) |
| `OutboundBlock` | `Parsers\OutboundBlock` | `chat_id`, `block` (binary) |
| `SubchainRequest` | `Parsers\SubchainRequest` | `chat_id`, `subchain`, `height`, `limit` |