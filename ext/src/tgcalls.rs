use libc::{c_int, c_void, c_char, size_t};
use std::ptr;
use std::ffi::{CStr, CString};
use ext_php_rs::prelude::*;
use ext_php_rs::binary::Binary;

macro_rules! raw_enum {
    ($name:ident { $($variant:ident),+ $(,)? }) => {
        impl $name {
            pub fn from_raw(value: c_int) -> Option<Self> {
                $(
                    if value == $name::$variant as c_int {
                        return Some($name::$variant);
                    }
                )+
                None
            }
        }
    };
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\ErrorCode")]
#[php(allow_native_discriminants)]
pub enum ntg_result_enum {
    // Others //
    #[php(name = "UNKNOWN", value = -1)]
    NTG_ERR_UNKNOWN = -1,
    #[php(name = "NULL_POINTER", value = -2)]
    NTG_ERR_NULL_POINTER = -2,

    // WebRTC //
    #[php(name = "RTC", value = -100)]
    NTG_ERR_RTC = -100,
    #[php(name = "SDP_PARSE", value = -101)]
    NTG_ERR_SDP_PARSE = -101,
    #[php(name = "TRANSPORT_PARSE", value = -102)]
    NTG_ERR_TRANSPORT_PARSE = -102,
    #[php(name = "RTMP_STREAMING_UNSUPPORTED", value = -103)]
    NTG_ERR_RTMP_STREAMING_UNSUPPORTED = -103,

    // Connection //
    #[php(name = "CONNECTION", value = -200)]
    NTG_ERR_CONNECTION = -200,
    #[php(name = "CONNECTION_NOT_FOUND", value = -201)]
    NTG_ERR_CONNECTION_NOT_FOUND = -201,
    #[php(name = "CONNECTION_ERROR", value = -202)]
    NTG_ERR_CONNECTION_ERROR = -202,
    #[php(name = "CRYPTO_ERROR", value = -203)]
    NTG_ERR_CRYPTO_ERROR = -203,
    #[php(name = "TELEGRAM_SERVER_ERROR", value = -204)]
    NTG_ERR_TELEGRAM_SERVER_ERROR = -204,
    #[php(name = "RTC_CONNECTION_NEEDED", value = -205)]
    NTG_ERR_RTC_CONNECTION_NEEDED = -205,
    #[php(name = "INVALID_PARAMS", value = -206)]
    NTG_ERR_INVALID_PARAMS = -206,

    // Signaling //
    #[php(name = "SIGNALING", value = -300)]
    NTG_ERR_SIGNALING = -300,
    #[php(name = "SIGNALING_ERROR", value = -301)]
    NTG_ERR_SIGNALING_ERROR = -301,
    #[php(name = "SIGNALING_UNSUPPORTED", value = -302)]
    NTG_ERR_SIGNALING_UNSUPPORTED = -302,

    // STREAM //
    #[php(name = "MEDIA", value = -400)]
    NTG_ERR_MEDIA = -400,
    #[php(name = "FILE_ERROR", value = -401)]
    NTG_ERR_FILE_ERROR = -401,
    #[php(name = "FFMPEG_ERROR", value = -402)]
    NTG_ERR_FFMPEG_ERROR = -402,
    #[php(name = "SHELL_ERROR", value = -403)]
    NTG_ERR_SHELL_ERROR = -403,
    #[php(name = "MEDIA_DEVICE_ERROR", value = -404)]
    NTG_ERR_MEDIA_DEVICE_ERROR = -404,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\MediaSource")]
#[php(allow_native_discriminants)]
pub enum ntg_media_source_enum {
    #[php(name = "FILE", value = 1)]
    NTG_MEDIA_SOURCE_FILE = 1,
    #[php(name = "SHELL", value = 2)]
    NTG_MEDIA_SOURCE_SHELL = 2,
    #[php(name = "FFMPEG", value = 3)]
    NTG_MEDIA_SOURCE_FFMPEG = 3,
    #[php(name = "DEVICE", value = 4)]
    NTG_MEDIA_SOURCE_DEVICE = 4,
    #[php(name = "DESKTOP", value = 5)]
    NTG_MEDIA_SOURCE_DESKTOP = 5,
    #[php(name = "EXTERNAL", value = 6)]
    NTG_MEDIA_SOURCE_EXTERNAL = 6,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\StreamDevice")]
#[php(allow_native_discriminants)]
pub enum ntg_stream_device_enum {
    #[php(name = "MICROPHONE")]
    NTG_STREAM_DEVICE_MICROPHONE,
    #[php(name = "SPEAKER")]
    NTG_STREAM_DEVICE_SPEAKER,
    #[php(name = "CAMERA")]
    NTG_STREAM_DEVICE_CAMERA,
    #[php(name = "SCREEN")]
    NTG_STREAM_DEVICE_SCREEN,
}

raw_enum!(ntg_stream_device_enum {
    NTG_STREAM_DEVICE_MICROPHONE,
    NTG_STREAM_DEVICE_SPEAKER,
    NTG_STREAM_DEVICE_CAMERA,
    NTG_STREAM_DEVICE_SCREEN,
});

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\StreamMode")]
#[php(allow_native_discriminants)]
pub enum ntg_stream_mode_enum {
    #[php(name = "CAPTURE")]
    NTG_STREAM_MODE_CAPTURE,
    #[php(name = "PLAYBACK")]
    NTG_STREAM_MODE_PLAYBACK,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\StreamType")]
#[php(allow_native_discriminants)]
pub enum ntg_stream_type_enum {
    #[php(name = "AUDIO")]
    NTG_STREAM_TYPE_AUDIO,
    #[php(name = "VIDEO")]
    NTG_STREAM_TYPE_VIDEO,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\StreamStatus")]
#[php(allow_native_discriminants)]
pub enum ntg_stream_status_enum {
    #[php(name = "ACTIVE")]
    NTG_STREAM_STATUS_ACTIVE,
    #[php(name = "PAUSED")]
    NTG_STREAM_STATUS_PAUSED,
    #[php(name = "IDLING")]
    NTG_STREAM_STATUS_IDLING,
}

raw_enum!(ntg_stream_status_enum {
    NTG_STREAM_STATUS_ACTIVE,
    NTG_STREAM_STATUS_PAUSED,
    NTG_STREAM_STATUS_IDLING,
});

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\ConnectionState")]
#[php(allow_native_discriminants)]
pub enum ntg_connection_state_enum {
    #[php(name = "CONNECTING")]
    NTG_CONNECTION_STATE_CONNECTING,
    #[php(name = "CONNECTED")]
    NTG_CONNECTION_STATE_CONNECTED,
    #[php(name = "FAILED")]
    NTG_CONNECTION_STATE_FAILED,
    #[php(name = "TIMEOUT")]
    NTG_CONNECTION_STATE_TIMEOUT,
    #[php(name = "CLOSED")]
    NTG_CONNECTION_STATE_CLOSED,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\ConnectionKind")]
#[php(allow_native_discriminants)]
pub enum ntg_connection_kind_enum {
    #[php(name = "NORMAL")]
    NTG_CONNECTION_KIND_NORMAL,
    #[php(name = "PRESENTATION")]
    NTG_CONNECTION_KIND_PRESENTATION,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\CallType")]
#[php(allow_native_discriminants)]
pub enum ntg_call_type_enum {
    #[php(name = "GROUP")]
    NTG_CALL_TYPE_GROUP,
    #[php(name = "OUTGOING")]
    NTG_CALL_TYPE_OUTGOING,
    #[php(name = "INCOMING")]
    NTG_CALL_TYPE_INCOMING,
    #[php(name = "P2P")]
    NTG_CALL_TYPE_P2P,
    #[php(name = "CONFERENCE")]
    NTG_CALL_TYPE_CONFERENCE,
}

raw_enum!(ntg_call_type_enum {
    NTG_CALL_TYPE_GROUP,
    NTG_CALL_TYPE_OUTGOING,
    NTG_CALL_TYPE_INCOMING,
    NTG_CALL_TYPE_P2P,
    NTG_CALL_TYPE_CONFERENCE,
});

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\MediaSegmentQuality")]
#[php(allow_native_discriminants)]
pub enum ntg_media_segment_quality_enum {
    #[php(name = "NONE")]
    NTG_MEDIA_SEGMENT_QUALITY_NONE,
    #[php(name = "THUMBNAIL")]
    NTG_MEDIA_SEGMENT_QUALITY_THUMBNAIL,
    #[php(name = "MEDIUM")]
    NTG_MEDIA_SEGMENT_QUALITY_MEDIUM,
    #[php(name = "FULL")]
    NTG_MEDIA_SEGMENT_QUALITY_FULL,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\MediaSegmentStatus")]
#[php(allow_native_discriminants)]
pub enum ntg_media_segment_part_status_enum {
    #[php(name = "NOT_READY")]
    NTG_MEDIA_SEGMENT_PART_STATUS_NOT_READY,
    #[php(name = "RESYNC_NEEDED")]
    NTG_MEDIA_SEGMENT_PART_STATUS_RESYNC_NEEDED,
    #[php(name = "DOWNLOADING")]
    NTG_MEDIA_SEGMENT_PART_STATUS_DOWNLOADING,
    #[php(name = "SUCCESS")]
    NTG_MEDIA_SEGMENT_PART_STATUS_SUCCESS,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\ConnectionMode")]
#[php(allow_native_discriminants)]
pub enum ntg_connection_mode_enum {
    #[php(name = "NONE")]
    NTG_CONNECTION_MODE_NONE,
    #[php(name = "RTC")]
    NTG_CONNECTION_MODE_RTC,
    #[php(name = "STREAM")]
    NTG_CONNECTION_MODE_STREAM,
    #[php(name = "RTMP")]
    NTG_CONNECTION_MODE_RTMP,
}

raw_enum!(ntg_connection_mode_enum {
    NTG_CONNECTION_MODE_NONE,
    NTG_CONNECTION_MODE_RTC,
    NTG_CONNECTION_MODE_STREAM,
    NTG_CONNECTION_MODE_RTMP,
});

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\LogLevel")]
#[php(allow_native_discriminants)]
pub enum ntg_log_level_enum {
    #[php(name = "DEBUG", value = 1)]
    NTG_LOG_DEBUG = 1 << 0,
    #[php(name = "INFO", value = 2)]
    NTG_LOG_INFO = 1 << 1,
    #[php(name = "WARNING", value = 4)]
    NTG_LOG_WARNING = 1 << 2,
    #[php(name = "ERROR", value = 8)]
    NTG_LOG_ERROR = 1 << 3,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
#[php_enum]
#[php(name = "TgCalls\\LogSource")]
#[php(allow_native_discriminants)]
pub enum ntg_log_source_enum {
    #[php(name = "WEBRTC_LOG", value = 1)]
    NTG_LOG_SOURCE_WEBRTC = 1 << 0,
    #[php(name = "SELF_LOG", value = 2)]
    NTG_LOG_SOURCE_SELF = 1 << 1,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_bytes_struct {
    pub data: *mut u8,
    pub len: size_t,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_log_message_struct {
    pub level: c_int,
    pub source: c_int,
    pub file: *const c_char,
    pub line: u32,
    pub message: *const c_char,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_connection_info_struct {
    pub state: c_int,
    pub kind: c_int,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_remote_source_struct {
    pub ssrc: u32,
    pub state: c_int,
    pub device: c_int,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_subchain_request_struct {
    pub subchain: i32,
    pub height: i32,
    pub limit: i32,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_audio_description_struct {
    pub media_source: c_int,
    pub sample_rate: u32,
    pub channel_count: u8,
    pub input: *mut c_char,
    pub keep_open: bool,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_call_info_struct {
    pub playback: c_int,
    pub capture: c_int,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_device_info_struct {
    pub name: *mut c_char,
    pub metadata: *mut c_char,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_media_devices_struct {
    pub microphone: *mut ntg_device_info_struct,
    pub microphone_len: size_t,
    pub speaker: *mut ntg_device_info_struct,
    pub speaker_len: size_t,
    pub camera: *mut ntg_device_info_struct,
    pub camera_len: size_t,
    pub screen: *mut ntg_device_info_struct,
    pub screen_len: size_t,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_media_state_struct {
    pub muted: bool,
    pub video_paused: bool,
    pub video_stopped: bool,
    pub presentation_paused: bool,
    pub presentation_stopped: bool,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_video_description_struct {
    pub media_source: c_int,
    pub width: i16,
    pub height: i16,
    pub fps: u8,
    pub input: *mut c_char,
    pub keep_open: bool,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_media_description_struct {
    pub microphone: *mut ntg_audio_description_struct,
    pub speaker: *mut ntg_audio_description_struct,
    pub camera: *mut ntg_video_description_struct,
    pub screen: *mut ntg_video_description_struct,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_frame_data_struct {
    pub absolute_capture_timestamp_ms: i64,
    pub rotation: c_int,
    pub width: u16,
    pub height: u16,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_participants_request_struct {
    pub ssrcs: *mut u32,
    pub ssrcs_len: size_t,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_ssrc_group_struct {
    pub semantics: *mut c_char,
    pub ssrcs: *mut u32,
    pub ssrcs_len: size_t,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_frame_struct {
    pub ssrc: i64,
    pub data: *mut u8,
    pub data_len: size_t,
    pub frame_data: ntg_frame_data_struct,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_segment_part_request_struct {
    pub segment_id: i64,
    pub part_id: i32,
    pub limit: i32,
    pub timestamp: i64,
    pub quality_update: bool,
    pub channel_id: i32,
    pub quality: c_int,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_ssrc_mapping_struct {
    pub user_id: i64,
    pub ssrc: i32,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_auth_params_struct {
    pub key_fingerprint: i64,
    pub g_a_or_b: *mut u8,
    pub g_a_or_b_len: size_t,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_conference_join_params_struct {
    pub payload: *mut c_char,
    pub public_key: *mut u8,
    pub public_key_len: size_t,
    pub block: *mut u8,
    pub block_len: size_t,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_dh_config_struct {
    pub g: i32,
    pub p: *mut u8,
    pub p_len: size_t,
    pub random: *mut u8,
    pub random_len: size_t,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_protocol_struct {
    pub min_layer: i32,
    pub max_layer: i32,
    pub udp_p2p: bool,
    pub udp_reflector: bool,
    pub library_versions: *mut *mut c_char,
    pub library_versions_len: size_t,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_rtc_server_struct {
    pub id: u64,
    pub ipv4: *mut c_char,
    pub ipv6: *mut c_char,
    pub port: u16,
    pub username: *mut c_char,
    pub password: *mut c_char,
    pub turn: bool,
    pub stun: bool,
    pub tcp: bool,
    pub peer_tag: *mut u8,
    pub peer_tag_len: size_t,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
#[derive(Debug, Clone, Copy)]
pub struct ntg_call_info_entry_struct {
    pub key: i64,
    pub value: ntg_call_info_struct,
}

#[repr(C)]
#[allow(dead_code, non_camel_case_types)]
pub struct ntg_instance_struct {
    _private: [u8; 0],
}

pub fn read_string(pointer: *const c_char) -> String {
    unsafe {
        if pointer.is_null() {
            String::new()
        } else {
            CStr::from_ptr(pointer).to_string_lossy().into_owned()
        }
    }
}

pub fn read_bytes(pointer: *const u8, length: size_t) -> Vec<u8> {
    unsafe {
        if pointer.is_null() || length == 0 {
            Vec::new()
        } else {
            std::slice::from_raw_parts(pointer, length).to_vec()
        }
    }
}

pub fn make_string(value: &str) -> PhpResult<CString> {
    CString::new(value).map_err(|e| PhpException::from_message(e.to_string()))
}

pub fn bytes_pointer(value: &[u8]) -> *const u8 {
    if value.is_empty() {
        ptr::null()
    } else {
        value.as_ptr()
    }
}

pub fn rotation_to_degrees(rotation: c_int) -> u16 {
    match rotation {
        1 => 90,
        2 => 180,
        3 => 270,
        _ => 0,
    }
}

pub fn rotation_from_degrees(degrees: u16) -> c_int {
    match degrees % 360 {
        90 => 1,
        180 => 2,
        270 => 3,
        _ => 0,
    }
}

#[derive(Debug, Clone, Copy)]
#[php_class]
#[php(name = "TgCalls\\NetworkInfo")]
pub struct NetworkInfo {
    #[php(prop, change_case = "snake_case")]
    pub kind: ntg_connection_kind_enum,
    #[php(prop, change_case = "snake_case")]
    pub state: ntg_connection_state_enum,
}

#[php_impl]
impl NetworkInfo {
    pub fn __construct(
        kind: ntg_connection_kind_enum,
        state: ntg_connection_state_enum
    ) -> Self {
        Self { kind, state }
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\AudioDescription")]
pub struct AudioDescription {
    #[php(prop, change_case = "snake_case")]
    pub media_source: ntg_media_source_enum,
    #[php(prop, change_case = "snake_case")]
    pub input: String,
    #[php(prop, change_case = "snake_case")]
    pub sample_rate: u32,
    #[php(prop, change_case = "snake_case")]
    pub channel_count: u8,
    #[php(prop, change_case = "snake_case")]
    pub keep_open: bool,
}

#[php_impl]
impl AudioDescription {
    #[php(defaults(keep_open = false))]
    pub fn __construct(
        media_source: ntg_media_source_enum,
        input: String,
        sample_rate: u32,
        channel_count: u8,
        keep_open: bool
    ) -> Self {
        Self { media_source, input, sample_rate, channel_count, keep_open }
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\VideoDescription")]
pub struct VideoDescription {
    #[php(prop, change_case = "snake_case")]
    pub media_source: ntg_media_source_enum,
    #[php(prop, change_case = "snake_case")]
    pub input: String,
    #[php(prop, change_case = "snake_case")]
    pub width: i16,
    #[php(prop, change_case = "snake_case")]
    pub height: i16,
    #[php(prop, change_case = "snake_case")]
    pub fps: u8,
    #[php(prop, change_case = "snake_case")]
    pub keep_open: bool,
}

#[php_impl]
impl VideoDescription {
    #[php(defaults(keep_open = false))]
    pub fn __construct(
        media_source: ntg_media_source_enum,
        input: String,
        width: i16,
        height: i16,
        fps: u8,
        keep_open: bool
    ) -> Self {
        Self { media_source, input, width, height, fps, keep_open }
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\MediaDescription")]
pub struct MediaDescription {
    pub microphone: Option<AudioDescription>,
    pub speaker: Option<AudioDescription>,
    pub camera: Option<VideoDescription>,
    pub screen: Option<VideoDescription>,
}

#[php_impl]
impl MediaDescription {
    pub fn __construct(
        microphone: Option<&AudioDescription>,
        speaker: Option<&AudioDescription>,
        camera: Option<&VideoDescription>,
        screen: Option<&VideoDescription>,
    ) -> Self {
        Self {
            microphone: microphone.cloned(),
            speaker: speaker.cloned(),
            camera: camera.cloned(),
            screen: screen.cloned(),
        }
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_microphone(&self) -> Option<AudioDescription> {
        self.microphone.clone()
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_speaker(&self) -> Option<AudioDescription> {
        self.speaker.clone()
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_camera(&self) -> Option<VideoDescription> {
        self.camera.clone()
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_screen(&self) -> Option<VideoDescription> {
        self.screen.clone()
    }
}

#[derive(Debug, Clone, Copy)]
#[php_class]
#[php(name = "TgCalls\\CallInfo")]
pub struct CallInfo {
    #[php(prop, change_case = "snake_case")]
    pub chat_id: i64,
    #[php(prop, change_case = "snake_case")]
    pub capture: ntg_stream_status_enum,
    #[php(prop, change_case = "snake_case")]
    pub playback: ntg_stream_status_enum,
}

#[php_impl]
impl CallInfo {
    pub fn __construct(
        chat_id: i64,
        capture: ntg_stream_status_enum,
        playback: ntg_stream_status_enum
    ) -> Self {
        Self { chat_id, capture, playback }
    }
}

#[derive(Debug, Clone, Copy)]
#[php_class]
#[php(name = "TgCalls\\MediaState")]
pub struct MediaState {
    #[php(prop, change_case = "snake_case")]
    pub muted: bool,
    #[php(prop, change_case = "snake_case")]
    pub video_paused: bool,
    #[php(prop, change_case = "snake_case")]
    pub video_stopped: bool,
    #[php(prop, change_case = "snake_case")]
    pub presentation_paused: bool,
    #[php(prop, change_case = "snake_case")]
    pub presentation_stopped: bool,
}

#[php_impl]
impl MediaState {
    #[php(defaults(presentation_stopped = false))]
    pub fn __construct(
        muted: bool,
        video_paused: bool,
        video_stopped: bool,
        presentation_paused: bool,
        presentation_stopped: bool
    ) -> Self {
        Self { muted, video_paused, video_stopped, presentation_paused, presentation_stopped }
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\RtcServer")]
pub struct RtcServer {
    #[php(prop, change_case = "snake_case")]
    pub id: i64,
    #[php(prop, name = "ipv4")]
    pub ipv4: String,
    #[php(prop, name = "ipv6")]
    pub ipv6: String,
    #[php(prop, change_case = "snake_case")]
    pub port: u16,
    #[php(prop, change_case = "snake_case")]
    pub turn: bool,
    #[php(prop, change_case = "snake_case")]
    pub stun: bool,
    #[php(prop, change_case = "snake_case")]
    pub tcp: bool,
    #[php(prop, change_case = "snake_case")]
    pub username: String,
    #[php(prop, change_case = "snake_case")]
    pub password: String,
    pub peer_tag: Vec<u8>,
}

#[php_impl]
impl RtcServer {
    pub fn __construct(
        id: i64,
        ipv4: String,
        ipv6: String,
        port: u16,
        turn: bool,
        stun: bool,
        tcp: bool,
        username: String,
        password: String,
        peer_tag: Binary<u8>
    ) -> Self {
        Self {
            id,
            ipv4,
            ipv6,
            port,
            turn,
            stun,
            tcp,
            username,
            password,
            peer_tag: peer_tag.to_vec()
        }
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_peer_tag(&self) -> Binary<u8> {
        Binary::from(self.peer_tag.clone())
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\Protocol")]
pub struct Protocol {
    #[php(prop, change_case = "snake_case")]
    pub min_layer: i32,
    #[php(prop, change_case = "snake_case")]
    pub max_layer: i32,
    #[php(prop, name = "udp_p2p")]
    pub udp_p2p: bool,
    #[php(prop, change_case = "snake_case")]
    pub udp_reflector: bool,
    #[php(prop, change_case = "snake_case")]
    pub library_versions: Vec<String>,
}

#[php_impl]
impl Protocol {
    pub fn __construct(
        min_layer: i32,
        max_layer: i32,
        udp_p2p: bool,
        udp_reflector: bool,
        library_versions: Vec<String>
    ) -> Self {
        Self { min_layer, max_layer, udp_p2p, udp_reflector, library_versions }
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\DhConfig")]
pub struct DhConfig {
    #[php(prop, change_case = "snake_case")]
    pub g: i32,
    pub p: Vec<u8>,
    pub random: Vec<u8>,
}

#[php_impl]
impl DhConfig {
    pub fn __construct(
        g: i32,
        p: Binary<u8>,
        random: Binary<u8>
    ) -> Self {
        Self { g, p: p.to_vec(), random: random.to_vec() }
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_p(&self) -> Binary<u8> {
        Binary::from(self.p.clone())
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_random(&self) -> Binary<u8> {
        Binary::from(self.random.clone())
    }
}

#[derive(Debug, Clone, Copy)]
#[php_class]
#[php(name = "TgCalls\\FrameData")]
pub struct FrameData {
    #[php(prop, change_case = "snake_case")]
    pub absolute_capture_timestamp_ms: i64,
    #[php(prop, change_case = "snake_case")]
    pub width: u16,
    #[php(prop, change_case = "snake_case")]
    pub height: u16,
    #[php(prop, change_case = "snake_case")]
    pub rotation: u16,
}

#[php_impl]
impl FrameData {
    pub fn __construct(
        absolute_capture_timestamp_ms: i64,
        width: u16,
        height: u16,
        rotation: u16
    ) -> Self {
        Self { absolute_capture_timestamp_ms, width, height, rotation }
    }
}

#[derive(Debug, Clone, Copy)]
#[php_class]
#[php(name = "TgCalls\\RemoteSource")]
pub struct RemoteSource {
    #[php(prop, change_case = "snake_case")]
    pub ssrc: u32,
    #[php(prop, change_case = "snake_case")]
    pub state: ntg_stream_status_enum,
    #[php(prop, change_case = "snake_case")]
    pub device: ntg_stream_device_enum,
}

#[php_impl]
impl RemoteSource {
    pub fn __construct(
        ssrc: u32,
        state: ntg_stream_status_enum,
        device: ntg_stream_device_enum
    ) -> Self {
        Self { ssrc, state, device }
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\SsrcGroup")]
pub struct SsrcGroup {
    #[php(prop, change_case = "snake_case")]
    pub semantics: String,
    #[php(prop, change_case = "snake_case")]
    pub ssrcs: Vec<i64>,
}

#[php_impl]
impl SsrcGroup {
    pub fn __construct(
        semantics: String,
        ssrcs: Vec<i64>
    ) -> Self {
        Self { semantics, ssrcs }
    }
}

#[derive(Debug, Clone, Copy)]
#[php_class]
#[php(name = "TgCalls\\SsrcMapping")]
pub struct SsrcMapping {
    #[php(prop, change_case = "snake_case")]
    pub user_id: i64,
    #[php(prop, change_case = "snake_case")]
    pub ssrc: i64,
}

#[php_impl]
impl SsrcMapping {
    pub fn __construct(
        user_id: i64,
        ssrc: i64
    ) -> Self {
        Self { user_id, ssrc }
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\DeviceInfo")]
pub struct DeviceInfo {
    #[php(prop, change_case = "snake_case")]
    pub name: String,
    #[php(prop, change_case = "snake_case")]
    pub metadata: String,
}

#[php_impl]
impl DeviceInfo {
    pub fn __construct(
        name: String,
        metadata: String
    ) -> Self {
        Self { name, metadata }
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\MediaDevices")]
pub struct MediaDevices {
    pub microphone: Vec<DeviceInfo>,
    pub speaker: Vec<DeviceInfo>,
    pub camera: Vec<DeviceInfo>,
    pub screen: Vec<DeviceInfo>,
}

#[php_impl]
impl MediaDevices {
    pub fn __construct(
        microphone: Option<&DeviceInfo>,
        speaker: Option<&DeviceInfo>,
        camera: Option<&DeviceInfo>,
        screen: Option<&DeviceInfo>
    ) -> Self {
        Self {
            microphone: microphone.cloned().into_iter().collect(),
            speaker: speaker.cloned().into_iter().collect(),
            camera: camera.cloned().into_iter().collect(),
            screen: screen.cloned().into_iter().collect()
        }
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_microphone(&self) -> Vec<DeviceInfo> {
        self.microphone.clone()
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_speaker(&self) -> Vec<DeviceInfo> {
        self.speaker.clone()
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_camera(&self) -> Vec<DeviceInfo> {
        self.camera.clone()
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_screen(&self) -> Vec<DeviceInfo> {
        self.screen.clone()
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\Frame")]
pub struct Frame {
    #[php(prop, change_case = "snake_case")]
    pub ssrc: i64,
    pub data: Vec<u8>,
    pub frame_data: FrameData,
}

#[php_impl]
impl Frame {
    pub fn __construct(
        ssrc: i64,
        data: Binary<u8>,
        frame_data: &FrameData
    ) -> Self {
        Self { ssrc, data: data.to_vec(), frame_data: *frame_data }
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_data(&self) -> Binary<u8> {
        Binary::from(self.data.clone())
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_frame_data(&self) -> FrameData {
        self.frame_data
    }
}

#[derive(Debug, Clone, Copy)]
#[php_class]
#[php(name = "TgCalls\\SegmentPartRequest")]
pub struct SegmentPartRequest {
    #[php(prop, change_case = "snake_case")]
    pub segment_id: i64,
    #[php(prop, change_case = "snake_case")]
    pub part_id: i32,
    #[php(prop, change_case = "snake_case")]
    pub limit: i32,
    #[php(prop, change_case = "snake_case")]
    pub timestamp: i64,
    #[php(prop, change_case = "snake_case")]
    pub quality_update: bool,
    #[php(prop, change_case = "snake_case")]
    pub channel_id: i32,
    #[php(prop, change_case = "snake_case")]
    pub quality: ntg_media_segment_quality_enum,
}

#[php_impl]
impl SegmentPartRequest {
    pub fn __construct(
        segment_id: i64,
        part_id: i32,
        limit: i32,
        timestamp: i64,
        quality_update: bool,
        channel_id: i32,
        quality: ntg_media_segment_quality_enum
    ) -> Self {
        Self { segment_id, part_id, limit, timestamp, quality_update, channel_id, quality }
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\AuthParams")]
pub struct AuthParams {
    pub g_a_or_b: Vec<u8>,
    #[php(prop, change_case = "snake_case")]
    pub key_fingerprint: i64,
}

#[php_impl]
impl AuthParams {
    pub fn __construct(
        g_a_or_b: Binary<u8>,
        key_fingerprint: i64
    ) -> Self {
        Self { g_a_or_b: g_a_or_b.to_vec(), key_fingerprint }
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_g_a_or_b(&self) -> Binary<u8> {
        Binary::from(self.g_a_or_b.clone())
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\ConferenceJoinParams")]
pub struct ConferenceJoinParams {
    #[php(prop, change_case = "snake_case")]
    pub payload: String,
    pub public_key: Vec<u8>,
    pub block: Vec<u8>,
}

#[php_impl]
impl ConferenceJoinParams {
    pub fn __construct(
        payload: String,
        public_key: Binary<u8>,
        block: Binary<u8>
    ) -> Self {
        Self { payload, public_key: public_key.to_vec(), block: block.to_vec() }
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_public_key(&self) -> Binary<u8> {
        Binary::from(self.public_key.clone())
    }

    #[php(getter, change_case = "snake_case")]
    pub fn get_block(&self) -> Binary<u8> {
        Binary::from(self.block.clone())
    }
}

#[derive(Debug, Clone)]
#[php_class]
#[php(name = "TgCalls\\LogMessage")]
pub struct LogMessage {
    #[php(prop, change_case = "snake_case")]
    pub level: ntg_log_level_enum,
    #[php(prop, change_case = "snake_case")]
    pub source: ntg_log_source_enum,
    #[php(prop, change_case = "snake_case")]
    pub file: String,
    #[php(prop, change_case = "snake_case")]
    pub line: u32,
    #[php(prop, change_case = "snake_case")]
    pub message: String,
}

#[php_impl]
impl LogMessage {
    pub fn __construct(
        level: ntg_log_level_enum,
        source: ntg_log_source_enum,
        file: String,
        line: u32,
        message: String
    ) -> Self {
        Self { level, source, file, line, message }
    }
}

#[allow(dead_code, non_camel_case_types)]
pub type ntg_log_cb = Option<unsafe extern "C" fn(message: ntg_log_message_struct, user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_upgrade_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    state: ntg_media_state_struct,
    user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_stream_end_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    stream_type: c_int,
    device: c_int,
    user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_connection_change_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    state: ntg_connection_info_struct,
    user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_frames_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    mode: c_int,
    device: c_int,
    frames: *const ntg_frame_struct,
    frames_len: size_t,
    user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_signaling_data_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    data: *const u8,
    data_len: size_t,
    user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_remote_source_change_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    state: ntg_remote_source_struct,
    user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_request_broadcast_part_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    request: ntg_segment_part_request_struct,
    user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_request_broadcast_timestamp_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_request_participants_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    request: ntg_participants_request_struct,
    user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_outbound_block_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    block: *const u8,
    block_len: size_t,
    user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_subchain_request_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    subchain_request: ntg_subchain_request_struct,
    user_data: *mut c_void)>;

#[allow(dead_code, non_camel_case_types)]
pub type ntg_update_emojis_callback_cb = Option<unsafe extern "C" fn(
    handle: *mut ntg_instance_struct,
    chat_id: i64,
    emojis: *const c_char,
    user_data: *mut c_void)>;

#[allow(dead_code)]
#[link(name = "ntgcalls")]
unsafe extern "C" {
    // --- Logger --- //
    pub fn ntg_set_log_callback(callback: ntg_log_cb, user_data: *mut c_void);

    // --- Core Client --- //
    pub fn ntg_instance_create() -> *mut ntg_instance_struct;
    pub fn ntg_instance_destroy(handle: *mut ntg_instance_struct);
    pub fn ntg_get_version() -> *const c_char;
    pub fn ntg_last_error() -> *const c_char;
    pub fn ntg_get_protocol(out: *mut ntg_protocol_struct) -> c_int;
    pub fn ntg_cpu_usage(handle: *mut ntg_instance_struct, out: *mut f64) -> c_int;
    pub fn ntg_ping(out: *mut *mut c_char) -> c_int;
    pub fn ntg_enable_glib_loop(enable: bool) -> c_int;

    // --- Memory --- //
    pub fn ntg_media_devices_free(value: *mut ntg_media_devices_struct);
    pub fn ntg_auth_params_free(value: *mut ntg_auth_params_struct);
    pub fn ntg_conference_join_params_free(value: *mut ntg_conference_join_params_struct);
    pub fn ntg_protocol_free(value: *mut ntg_protocol_struct);
    pub fn ntg_call_info_entry_free(entries: *mut ntg_call_info_entry_struct, len: size_t);
    pub fn ntg_string_free(value: *mut c_char);
    pub fn ntg_bytes_free(value: *mut c_void);

    // --- Media Devices --- //
    pub fn ntg_get_media_devices(out: *mut ntg_media_devices_struct) -> c_int;

    // --- P2P Methods --- //
    pub fn ntg_create_p2p_call(handle: *mut ntg_instance_struct, user_id: i64) -> c_int;
    pub fn ntg_init_exchange(
        handle: *mut ntg_instance_struct,
        user_id: i64,
        dh_config: ntg_dh_config_struct,
        ga_hash: *const u8,
        ga_hash_len: size_t,
        out: *mut *mut u8,
        out_len: *mut size_t
    ) -> c_int;
    pub fn ntg_exchange_keys(
        handle: *mut ntg_instance_struct,
        user_id: i64,
        g_a_or_b: *const u8,
        g_a_or_b_len: size_t,
        fingerprint: i64,
        out: *mut ntg_auth_params_struct
    ) -> c_int;
    pub fn ntg_skip_exchange(
        handle: *mut ntg_instance_struct,
        user_id: i64,
        encryption_key: *const u8,
        encryption_key_len: size_t,
        is_outgoing: bool
    ) -> c_int;
    pub fn ntg_connect_p2p(
        handle: *mut ntg_instance_struct,
        user_id: i64,
        servers: *const ntg_rtc_server_struct,
        servers_len: size_t,
        versions: *const *const c_char,
        versions_len: size_t,
        p2p_allowed: bool,
        custom_parameters: *const c_char
    ) -> c_int;
    pub fn ntg_send_signaling_data(
        handle: *mut ntg_instance_struct,
        chat_id: i64,
        msg_key: *const u8,
        msg_key_len: size_t
    ) -> c_int;
    pub fn ntg_get_emojis_fingerprint(handle: *mut ntg_instance_struct, chat_id: i64, out: *mut *mut c_char) -> c_int;

    // --- Group Call Methods (RTC) --- //
    pub fn ntg_create_call(handle: *mut ntg_instance_struct, chat_id: i64, out: *mut *mut c_char) -> c_int;
    pub fn ntg_connect(
        handle: *mut ntg_instance_struct,
        chat_id: i64,
        params: *const c_char,
        is_presentation: bool
    ) -> c_int;
    pub fn ntg_stop(handle: *mut ntg_instance_struct, chat_id: i64) -> c_int;
    pub fn ntg_calls(handle: *mut ntg_instance_struct, out: *mut *mut ntg_call_info_entry_struct, out_len: *mut size_t) -> c_int;

    // --- Presentation Methods --- //
    pub fn ntg_init_presentation(handle: *mut ntg_instance_struct, chat_id: i64, out: *mut *mut c_char) -> c_int;
    pub fn ntg_stop_presentation(handle: *mut ntg_instance_struct, chat_id: i64) -> c_int;
    pub fn ntg_add_incoming_video(
        handle: *mut ntg_instance_struct,
        chat_id: i64,
        user_id: i64,
        endpoint: *const c_char,
        ssrc_groups: *const ntg_ssrc_group_struct,
        ssrc_groups_len: size_t,
        out: *mut u32
    ) -> c_int;
    pub fn ntg_remove_incoming_video(handle: *mut ntg_instance_struct, chat_id: i64, endpoint: *const c_char, out: *mut bool) -> c_int;
    pub fn ntg_update_audio_ssrc_mappings(
        handle: *mut ntg_instance_struct,
        chat_id: i64,
        ssrc_groups: *const ntg_ssrc_mapping_struct,
        ssrc_groups_len: size_t
    ) -> c_int;

    // --- Conference Methods --- //
    pub fn ntg_init_conference(
        handle: *mut ntg_instance_struct,
        chat_id: i64,
        user_id: i64,
        last_block: *const u8,
        last_block_len: size_t,
        out: *mut ntg_conference_join_params_struct
    ) -> c_int;
    pub fn ntg_apply_blocks(
        handle: *mut ntg_instance_struct,
        chat_id: i64,
        subchain: i32,
        next_offset: i32,
        blocks: *const ntg_bytes_struct,
        blocks_len: size_t,
        from_short_poll: bool
    ) -> c_int;
    pub fn ntg_finish_subchain_request(handle: *mut ntg_instance_struct, chat_id: i64, subchain: i32) -> c_int;

    // --- Stream Control Methods --- //
    pub fn ntg_set_stream_sources(
        handle: *mut ntg_instance_struct,
        chat_id: i64,
        mode: c_int,
        media: ntg_media_description_struct
    ) -> c_int;
    pub fn ntg_pause(handle: *mut ntg_instance_struct, chat_id: i64, out: *mut bool) -> c_int;
    pub fn ntg_resume(handle: *mut ntg_instance_struct, chat_id: i64, out: *mut bool) -> c_int;
    pub fn ntg_mute(handle: *mut ntg_instance_struct, chat_id: i64, out: *mut bool) -> c_int;
    pub fn ntg_unmute(handle: *mut ntg_instance_struct, chat_id: i64, out: *mut bool) -> c_int;

    // --- Get State/Info Methods --- //
    pub fn ntg_time(
        handle: *mut ntg_instance_struct,
        chat_id: i64,
        mode: c_int,
        out: *mut u64
    ) -> c_int;
    pub fn ntg_get_state(
        handle: *mut ntg_instance_struct,
        chat_id: i64,
        out: *mut ntg_media_state_struct
    ) -> c_int;
    pub fn ntg_get_call_type(handle: *mut ntg_instance_struct, chat_id: i64, out: *mut c_int) -> c_int;
    pub fn ntg_get_connection_mode(handle: *mut ntg_instance_struct, chat_id: i64, out: *mut c_int) -> c_int;

    // --- Data Sending Methods --- //
    pub fn ntg_send_external_frame(
        handle: *mut ntg_instance_struct,
        chat_id: i64,
        device: c_int,
        data: *const u8,
        data_len: size_t,
        frame_data: ntg_frame_data_struct
    ) -> c_int;
    pub fn ntg_send_broadcast_timestamp(handle: *mut ntg_instance_struct, chat_id: i64, timestamp: i64) -> c_int;
    pub fn ntg_send_broadcast_part(
        handle: *mut ntg_instance_struct,
        chat_id: i64,
        segment_id: i64,
        part_id: i32,
        status: c_int,
        quality_update: bool,
        data: *const u8,
        data_len: size_t
    ) -> c_int;

    // --- Callback Registration Methods --- //
    pub fn ntg_on_upgrade_callback(handle: *mut ntg_instance_struct, callback: ntg_upgrade_callback_cb, user_data: *mut c_void) -> c_int;
    pub fn ntg_on_stream_end_callback(handle: *mut ntg_instance_struct, callback: ntg_stream_end_callback_cb, user_data: *mut c_void) -> c_int;
    pub fn ntg_on_connection_change_callback(handle: *mut ntg_instance_struct, callback: ntg_connection_change_callback_cb, user_data: *mut c_void) -> c_int;
    pub fn ntg_on_frames_callback(handle: *mut ntg_instance_struct, callback: ntg_frames_callback_cb, user_data: *mut c_void) -> c_int;
    pub fn ntg_on_signaling_data_callback(handle: *mut ntg_instance_struct, callback: ntg_signaling_data_callback_cb, user_data: *mut c_void) -> c_int;
    pub fn ntg_on_remote_source_change_callback(handle: *mut ntg_instance_struct, callback: ntg_remote_source_change_callback_cb, user_data: *mut c_void) -> c_int;
    pub fn ntg_on_request_broadcast_part_callback(handle: *mut ntg_instance_struct, callback: ntg_request_broadcast_part_callback_cb, user_data: *mut c_void) -> c_int;
    pub fn ntg_on_request_broadcast_timestamp_callback(handle: *mut ntg_instance_struct, callback: ntg_request_broadcast_timestamp_callback_cb, user_data: *mut c_void) -> c_int;
    pub fn ntg_on_request_participants_callback(handle: *mut ntg_instance_struct, callback: ntg_request_participants_callback_cb, user_data: *mut c_void) -> c_int;
    pub fn ntg_on_outbound_block_callback(handle: *mut ntg_instance_struct, callback: ntg_outbound_block_callback_cb, user_data: *mut c_void) -> c_int;
    pub fn ntg_on_subchain_request_callback(handle: *mut ntg_instance_struct, callback: ntg_subchain_request_callback_cb, user_data: *mut c_void) -> c_int;
    pub fn ntg_on_update_emojis_callback(handle: *mut ntg_instance_struct, callback: ntg_update_emojis_callback_cb, user_data: *mut c_void) -> c_int;
}