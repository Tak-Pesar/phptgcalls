use libc::{c_int, c_void, c_char, size_t};
use tokio::sync::mpsc::UnboundedSender;
use ext_php_rs::prelude::*;
use ext_php_rs::zend::ce;

use crate::tgcalls::*;

pub type EventSender = UnboundedSender<Vec<u8>>;

pub fn check(result: c_int, name: &str) -> PhpResult<()> {
    if result == 0 {
        return Ok(());
    }

    let reason = read_string(unsafe { ntg_last_error() });

    let message = if reason.is_empty() {
        format!("{} failed with code : {}", name, result)
    } else {
        format!("{} failed : {}", name, reason)
    };

    Err(PhpException::new(message, result, ce::exception()))
}

pub struct Packet {
    buffer: Vec<u8>,
}

impl Packet {
    pub fn new(id: u8, chat_id: i64, capacity: usize) -> Self {
        let mut buffer = Vec::with_capacity(4 + 1 + 8 + capacity);

        buffer.extend_from_slice(&0u32.to_le_bytes());
        buffer.push(id);
        buffer.extend_from_slice(&chat_id.to_le_bytes());

        Self { buffer }
    }

    pub fn byte(mut self, value: bool) -> Self {
        self.buffer.push(if value { 1 } else { 0 });
        self
    }

    pub fn short(mut self, value: u16) -> Self {
        self.buffer.extend_from_slice(&value.to_le_bytes());
        self
    }

    pub fn int(mut self, value: i32) -> Self {
        self.buffer.extend_from_slice(&value.to_le_bytes());
        self
    }

    pub fn long(mut self, value: i64) -> Self {
        self.buffer.extend_from_slice(&value.to_le_bytes());
        self
    }

    pub fn bytes(mut self, value: &[u8]) -> Self {
        self.buffer.extend_from_slice(&(value.len() as u32).to_le_bytes());
        self.buffer.extend_from_slice(value);
        self
    }

    pub fn finish(mut self) -> Vec<u8> {
        let length = (self.buffer.len() - 4) as u32;

        self.buffer[..4].copy_from_slice(&length.to_le_bytes());
        self.buffer
    }
}

unsafe fn dispatch(user_data: *mut c_void, packet: Packet) {
    unsafe {
        if user_data.is_null() {
            return;
        }
        let tx = &*(user_data as *const EventSender);
        #[allow(unused_must_use)] tx.send(packet.finish());
    }
}

unsafe fn slice<'a, T>(pointer: *const T, length: size_t) -> &'a [T] {
    unsafe {
        if pointer.is_null() || length == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(pointer, length)
        }
    }
}

// ID 1 : Stream //
pub unsafe extern "C" fn proxy_on_stream(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    stream_type: c_int,
    device: c_int,
    user_data: *mut c_void,
) {
    unsafe {
        dispatch(user_data, Packet::new(1, chat_id, 4 + 4).int(stream_type).int(device));
    }
}

// ID 2 : Upgrade //
pub unsafe extern "C" fn proxy_on_upgrade(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    media_state: ntg_media_state_struct,
    user_data: *mut c_void,
) {
    unsafe {
        dispatch(user_data, Packet::new(2, chat_id, 5)
            .byte(media_state.muted)
            .byte(media_state.video_paused)
            .byte(media_state.video_stopped)
            .byte(media_state.presentation_paused)
            .byte(media_state.presentation_stopped));
    }
}

// ID 3 : Connection //
pub unsafe extern "C" fn proxy_on_connection(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    network_info: ntg_connection_info_struct,
    user_data: *mut c_void,
) {
    unsafe {
        dispatch(user_data, Packet::new(3, chat_id, 4 + 4).int(network_info.kind).int(network_info.state));
    }
}

// ID 4 : Signaling //
pub unsafe extern "C" fn proxy_on_signaling_data(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    data: *const u8,
    data_len: size_t,
    user_data: *mut c_void,
) {
    unsafe {
        dispatch(user_data, Packet::new(4, chat_id, 4 + data_len).bytes(slice(data, data_len)));
    }
}

// ID 5 : Frame //
pub unsafe extern "C" fn proxy_on_frame(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    stream_mode: c_int,
    device: c_int,
    frames: *const ntg_frame_struct,
    frames_len: size_t,
    user_data: *mut c_void,
) {
    unsafe {
        for frame in slice(frames, frames_len) {
            dispatch(user_data, Packet::new(5, chat_id, 42 + frame.data_len)
                .int(stream_mode)
                .int(device)
                .long(frame.ssrc)
                .bytes(slice(frame.data, frame.data_len))
                .long(frame.frame_data.absolute_capture_timestamp_ms)
                .short(frame.frame_data.width)
                .short(frame.frame_data.height)
                .short(rotation_to_degrees(frame.frame_data.rotation))
                .long(frames_len as i64));
        }
    }
}

// ID 6 : RemoteSource //
pub unsafe extern "C" fn proxy_on_remote_source(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    remote_source: ntg_remote_source_struct,
    user_data: *mut c_void,
) {
    unsafe {
        dispatch(user_data, Packet::new(6, chat_id, 4 + 4 + 4)
            .int(remote_source.ssrc as i32)
            .int(remote_source.state)
            .int(remote_source.device));
    }
}

// ID 7 : BroadcastTimestamp //
pub unsafe extern "C" fn proxy_on_broadcast_timestamp(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    user_data: *mut c_void,
) {
    unsafe {
        dispatch(user_data, Packet::new(7, chat_id, 0));
    }
}

// ID 8 : BroadcastPart //
pub unsafe extern "C" fn proxy_on_broadcast_part(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    request: ntg_segment_part_request_struct,
    user_data: *mut c_void,
) {
    unsafe {
        dispatch(user_data, Packet::new(8, chat_id, 33)
            .long(request.segment_id)
            .int(request.part_id)
            .int(request.limit)
            .long(request.timestamp)
            .byte(request.quality_update)
            .int(request.channel_id)
            .int(request.quality));
    }
}

// ID 9 : Emojis //
pub unsafe extern "C" fn proxy_on_emojis(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    emojis: *const c_char,
    user_data: *mut c_void,
) {
    unsafe {
        let emojis = read_string(emojis);
        dispatch(user_data, Packet::new(9, chat_id, 4 + emojis.len()).bytes(emojis.as_bytes()));
    }
}

// ID 10 : Participants //
pub unsafe extern "C" fn proxy_on_participants(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    request: ntg_participants_request_struct,
    user_data: *mut c_void,
) {
    unsafe {
        let ssrcs = slice(request.ssrcs, request.ssrcs_len);
        let mut packet = Packet::new(10, chat_id, 4 + ssrcs.len() * 4).int(ssrcs.len() as i32);
        for ssrc in ssrcs {
            packet = packet.int(*ssrc as i32);
        }
        dispatch(user_data, packet);
    }
}

// ID 11 : OutboundBlock //
pub unsafe extern "C" fn proxy_on_outbound_block(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    block: *const u8,
    block_len: size_t,
    user_data: *mut c_void,
) {
    unsafe {
        dispatch(user_data, Packet::new(11, chat_id, 4 + block_len).bytes(slice(block, block_len)));
    }
}

// ID 12 : SubchainRequest //
pub unsafe extern "C" fn proxy_on_subchain_request(
    _handle: *mut ntg_instance_struct,
    chat_id: i64,
    request: ntg_subchain_request_struct,
    user_data: *mut c_void,
) {
    unsafe {
        dispatch(user_data, Packet::new(12, chat_id, 4 + 4 + 4)
            .int(request.subchain)
            .int(request.height)
            .int(request.limit));
    }
}