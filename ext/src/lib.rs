use libc::{c_int, c_void, c_char, size_t};
use once_cell::sync::Lazy;
use tokio::runtime::{Builder, Runtime};
use tokio::io::AsyncWriteExt;
use std::os::unix::io::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use std::ffi::CString;
use std::io::Write;
use std::ptr;
use ext_php_rs::prelude::*;
use ext_php_rs::types::{Zval, ZendHashTable};
use ext_php_rs::binary::Binary;
use colored::*;

pub mod tgcalls;
pub mod helper;

use helper::check;

static RUNTIME: Lazy<Runtime> = Lazy::new(|| {
    Builder::new_multi_thread()
        .worker_threads(1)
        .thread_name("phptgcalls")
        .enable_all()
        .build()
        .expect("Failed to create Tokio runtime")
});

static LOG_MASK: AtomicI32 = AtomicI32::new(0);

#[php_const]
pub const PHP_TGCALLS_VERSION: &str = "0.1.0";

#[php_function]
pub fn tgcalls_get_protocol() -> PhpResult<Zval> {
    unsafe {
        let mut proto = tgcalls::ntg_protocol_struct {
            min_layer: 0,
            max_layer: 0,
            udp_p2p: false,
            udp_reflector: false,
            library_versions: ptr::null_mut(),
            library_versions_len: 0,
        };

        check(tgcalls::ntg_get_protocol(&mut proto), "ntg_get_protocol")?;

        let mut versions = Vec::new();

        if !proto.library_versions.is_null() {
            for i in 0..proto.library_versions_len {
                versions.push(tgcalls::read_string(*proto.library_versions.add(i)));
            }
        }

        let mut arr = ZendHashTable::new();

        arr.insert("min_layer", proto.min_layer).ok();
        arr.insert("max_layer", proto.max_layer).ok();
        arr.insert("udp_p2p", proto.udp_p2p).ok();
        arr.insert("udp_reflector", proto.udp_reflector).ok();
        arr.insert("library_versions", versions).ok();

        tgcalls::ntg_protocol_free(&mut proto);

        let mut zval = Zval::new();

        zval.set_hashtable(arr);

        Ok(zval)
    }
}

#[php_function]
pub fn tgcalls_get_media_devices() -> PhpResult<Zval> {
    unsafe {
        let mut devices = tgcalls::ntg_media_devices_struct {
            microphone: ptr::null_mut(),
            microphone_len: 0,
            speaker: ptr::null_mut(),
            speaker_len: 0,
            camera: ptr::null_mut(),
            camera_len: 0,
            screen: ptr::null_mut(),
            screen_len: 0,
        };

        check(tgcalls::ntg_get_media_devices(&mut devices), "ntg_get_media_devices")?;

        let convert_list = |ptr: *mut tgcalls::ntg_device_info_struct, size: size_t| -> Zval {
            let mut list = ZendHashTable::new();

            if !ptr.is_null() {
                for i in 0..size {
                    let device_struct = *ptr.add(i);

                    let mut props = ZendHashTable::new();

                    props.insert("name", tgcalls::read_string(device_struct.name)).ok();
                    props.insert("metadata", tgcalls::read_string(device_struct.metadata)).ok();

                    let mut device = Zval::new();

                    device.set_hashtable(props);

                    list.push(device).ok();
                }
            }
            let mut devices = Zval::new();

            devices.set_hashtable(list);

            devices
        };

        let mut arr = ZendHashTable::new();

        arr.insert("microphone", convert_list(devices.microphone, devices.microphone_len)).ok();
        arr.insert("speaker", convert_list(devices.speaker, devices.speaker_len)).ok();
        arr.insert("camera", convert_list(devices.camera, devices.camera_len)).ok();
        arr.insert("screen", convert_list(devices.screen, devices.screen_len)).ok();

        tgcalls::ntg_media_devices_free(&mut devices);

        let mut zval = Zval::new();

        zval.set_hashtable(arr);

        Ok(zval)
    }
}

#[php_function]
pub fn tgcalls_get_version() -> String {
    unsafe {
        tgcalls::read_string(tgcalls::ntg_get_version())
    }
}

#[php_function]
pub fn tgcalls_ping() -> PhpResult<String> {
    unsafe {
        let mut buffer: *mut c_char = ptr::null_mut();

        check(tgcalls::ntg_ping(&mut buffer), "ntg_ping")?;

        let pong = tgcalls::read_string(buffer);

        tgcalls::ntg_string_free(buffer);

        Ok(pong)
    }
}

#[php_function]
pub fn tgcalls_enable_glib_loop(enable: bool) -> bool {
    unsafe {
        tgcalls::ntg_enable_glib_loop(enable) == 0
    }
}

unsafe extern "C" fn log_handler(log_message: tgcalls::ntg_log_message_struct, _user_data: *mut c_void) {

    let mask = LOG_MASK.load(Ordering::Relaxed);

    if mask == 0 || (log_message.level & mask) == 0 {
        return;
    }

    let message = if log_message.message.is_null() {
        "No message".to_string()
    } else {
        tgcalls::read_string(log_message.message)
    };

    let file = if log_message.file.is_null() {
        "unknown".to_string()
    } else {
        tgcalls::read_string(log_message.file)
    };

    let level = match log_message.level {
        8 => "ERROR".red().bold(),
        4 => "WARN".yellow().bold(),
        2 => "INFO".green(),
        1 => "DEBUG".blue(),
        _ => "UNKNOWN".purple(),
    };

    let log_line = format!(
        "[TgCalls {}] {}:{} | {}\n",
        level,
        file,
        log_message.line,
        message
    );

    #[allow(unused_must_use)] std::io::stderr().write_all(log_line.as_bytes());
}

#[php_function]
pub fn tgcalls_set_log_level(mask: i32) {
    LOG_MASK.store(mask, Ordering::Relaxed);
    unsafe {
        if mask != 0 {
            tgcalls::ntg_set_log_callback(Some(log_handler), ptr::null_mut());
        } else {
            tgcalls::ntg_set_log_callback(None, ptr::null_mut());
        }
    }
}

pub struct Instance {
    handle: *mut tgcalls::ntg_instance_struct,
    senders: Mutex<Vec<Arc<helper::EventSender>>>,
}

unsafe impl Send for Instance {}

unsafe impl Sync for Instance {}

impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            if !self.handle.is_null() {
                tgcalls::ntg_instance_destroy(self.handle);
            }
        }
    }
}

#[php_class]
pub struct TgcallsClient {
    instance: Arc<Instance>,
    peer_id: i64,
}

impl TgcallsClient {
    fn handle(&self) -> *mut tgcalls::ntg_instance_struct {
        self.instance.handle
    }

    fn toggle(
        &self,
        func: unsafe extern "C" fn(*mut tgcalls::ntg_instance_struct, i64, *mut bool) -> c_int,
        name: &str
    ) -> PhpResult<bool> {
        unsafe {
            let mut changed = false;

            check(func(self.handle(), self.peer_id, &mut changed), name)?;

            Ok(changed)
        }
    }

    fn take_string(buffer: *mut c_char) -> String {
        unsafe {
            let value = tgcalls::read_string(buffer);

            if !buffer.is_null() {
                tgcalls::ntg_string_free(buffer);
            }

            value
        }
    }
}

#[php_impl]
#[php(change_method_case = "snake_case")]
impl TgcallsClient {

    pub fn __construct(peer_id: i64) -> PhpResult<Self> {
        unsafe {
            let handle = tgcalls::ntg_instance_create();

            if handle.is_null() {
                return Err(PhpException::from_message("ntg_instance_create failed".to_string()));
            }

            Ok(TgcallsClient {
                instance: Arc::new(Instance { handle, senders: Mutex::new(Vec::new()) }),
                peer_id,
            })
        }
    }

    #[php(defaults(p2p = false))]
    pub fn create(&self, p2p: bool) -> PhpResult<String> {
        unsafe {
            if p2p {
                check(tgcalls::ntg_create_p2p_call(self.handle(), self.peer_id), "ntg_create_p2p_call")?;

                Ok(String::new())
            } else {
                let mut out_buffer: *mut c_char = ptr::null_mut();

                check(tgcalls::ntg_create_call(self.handle(), self.peer_id, &mut out_buffer), "ntg_create_call")?;

                Ok(Self::take_string(out_buffer))
            }
        }
    }

    pub fn set_stream(&self, stream_mode: tgcalls::ntg_stream_mode_enum, desc: &tgcalls::MediaDescription) -> PhpResult<bool> {
        unsafe {
            let mut inputs: Vec<CString> = Vec::new();

            let mut audio = |source: &Option<tgcalls::AudioDescription>| -> PhpResult<Option<tgcalls::ntg_audio_description_struct>> {
                match source {
                    Some(description) => {
                        let input = tgcalls::make_string(&description.input)?;
                        let raw = tgcalls::ntg_audio_description_struct {
                            media_source: description.media_source as c_int,
                            sample_rate: description.sample_rate,
                            channel_count: description.channel_count,
                            input: input.as_ptr() as *mut c_char,
                            keep_open: description.keep_open,
                        };
                        inputs.push(input);
                        Ok(Some(raw))
                    },
                    None => Ok(None),
                }
            };

            let mut microphone = audio(&desc.microphone)?;
            let mut speaker = audio(&desc.speaker)?;

            let mut video = |source: &Option<tgcalls::VideoDescription>| -> PhpResult<Option<tgcalls::ntg_video_description_struct>> {
                match source {
                    Some(description) => {
                        let input = tgcalls::make_string(&description.input)?;
                        let raw = tgcalls::ntg_video_description_struct {
                            media_source: description.media_source as c_int,
                            width: description.width,
                            height: description.height,
                            fps: description.fps,
                            input: input.as_ptr() as *mut c_char,
                            keep_open: description.keep_open,
                        };
                        inputs.push(input);
                        Ok(Some(raw))
                    },
                    None => Ok(None),
                }
            };

            let mut camera = video(&desc.camera)?;
            let mut screen = video(&desc.screen)?;

            let media = tgcalls::ntg_media_description_struct {
                microphone: microphone.as_mut().map_or(ptr::null_mut(), |raw| raw as *mut _),
                speaker: speaker.as_mut().map_or(ptr::null_mut(), |raw| raw as *mut _),
                camera: camera.as_mut().map_or(ptr::null_mut(), |raw| raw as *mut _),
                screen: screen.as_mut().map_or(ptr::null_mut(), |raw| raw as *mut _),
            };

            check(tgcalls::ntg_set_stream_sources(self.handle(), self.peer_id, stream_mode as c_int, media), "ntg_set_stream_sources")?;

            Ok(true)
        }
    }

    #[php(defaults(presentation = false))]
    pub fn connect(&self, params_json: String, presentation: bool) -> PhpResult<bool> {
        unsafe {
            let c_connect_data = tgcalls::make_string(&params_json)?;

            check(tgcalls::ntg_connect(self.handle(), self.peer_id, c_connect_data.as_ptr(), presentation), "ntg_connect")?;

            Ok(true)
        }
    }

    pub fn init_exchange(
        &self,
        dh_config: &tgcalls::DhConfig,
        g_a_hash: Option<Binary<u8>>
    ) -> PhpResult<Binary<u8>> {
        unsafe {
            let mut out_buffer: *mut u8 = ptr::null_mut();
            let mut out_size: size_t = 0;

            let (g_a_ptr, g_a_len) = if let Some(ref bin) = g_a_hash {
                (tgcalls::bytes_pointer(bin), bin.len())
            } else {
                (ptr::null(), 0)
            };

            let config = tgcalls::ntg_dh_config_struct {
                g: dh_config.g,
                p: tgcalls::bytes_pointer(&dh_config.p) as *mut u8,
                p_len: dh_config.p.len(),
                random: tgcalls::bytes_pointer(&dh_config.random) as *mut u8,
                random_len: dh_config.random.len(),
            };

            check(tgcalls::ntg_init_exchange(
                self.handle(),
                self.peer_id,
                config,
                g_a_ptr,
                g_a_len,
                &mut out_buffer,
                &mut out_size
            ), "ntg_init_exchange")?;

            let g_a_or_b = tgcalls::read_bytes(out_buffer, out_size);

            if !out_buffer.is_null() {
                tgcalls::ntg_bytes_free(out_buffer as *mut c_void);
            }

            Ok(Binary::from(g_a_or_b))
        }
    }

    pub fn exchange_keys(
        &self,
        g_a_or_b: Binary<u8>,
        fingerprint: Option<i64>
    ) -> PhpResult<tgcalls::AuthParams> {
        unsafe {
            let mut auth_params = tgcalls::ntg_auth_params_struct {
                key_fingerprint: 0,
                g_a_or_b: ptr::null_mut(),
                g_a_or_b_len: 0,
            };

            check(tgcalls::ntg_exchange_keys(
                self.handle(),
                self.peer_id,
                tgcalls::bytes_pointer(&g_a_or_b),
                g_a_or_b.len(),
                fingerprint.unwrap_or(0),
                &mut auth_params
            ), "ntg_exchange_keys")?;

            let result = tgcalls::AuthParams {
                g_a_or_b: tgcalls::read_bytes(auth_params.g_a_or_b, auth_params.g_a_or_b_len),
                key_fingerprint: auth_params.key_fingerprint,
            };

            tgcalls::ntg_auth_params_free(&mut auth_params);

            Ok(result)
        }
    }

    pub fn skip_exchange(
        &self,
        encryption_key: Binary<u8>,
        is_outgoing: bool
    ) -> PhpResult<bool> {
        unsafe {
            check(tgcalls::ntg_skip_exchange(
                self.handle(),
                self.peer_id,
                tgcalls::bytes_pointer(&encryption_key),
                encryption_key.len(),
                is_outgoing
            ), "ntg_skip_exchange")?;

            Ok(true)
        }
    }

    pub fn connect_peer(
        &self,
        servers: &Zval,
        protocol_versions: Vec<String>,
        p2p_allowed: bool,
        custom_parameters: Option<String>
    ) -> PhpResult<bool> {
        unsafe {
            let mut strings: Vec<CString> = Vec::new();
            let mut tags: Vec<Vec<u8>> = Vec::new();
            let mut c_servers: Vec<tgcalls::ntg_rtc_server_struct> = Vec::new();

            if let Some(hashtable) = servers.array() {
                for (_idx, val) in hashtable.iter() {
                    let server = val.try_extract::<ClassRef<tgcalls::RtcServer>>()?;

                    for value in [&server.ipv4, &server.ipv6, &server.username, &server.password] {
                        strings.push(tgcalls::make_string(value)?);
                    }
                    tags.push(server.peer_tag.clone());

                    let fields = &strings[strings.len() - 4..];
                    let tag = &tags[tags.len() - 1];

                    c_servers.push(tgcalls::ntg_rtc_server_struct {
                        id: server.id as u64,
                        ipv4: fields[0].as_ptr() as *mut c_char,
                        ipv6: fields[1].as_ptr() as *mut c_char,
                        port: server.port,
                        username: fields[2].as_ptr() as *mut c_char,
                        password: fields[3].as_ptr() as *mut c_char,
                        turn: server.turn,
                        stun: server.stun,
                        tcp: server.tcp,
                        peer_tag: tgcalls::bytes_pointer(tag) as *mut u8,
                        peer_tag_len: tag.len(),
                    });
                }
            }

            let mut versions: Vec<CString> = Vec::new();

            for version in protocol_versions.iter() {
                versions.push(tgcalls::make_string(version)?);
            }

            let c_versions: Vec<*const c_char> = versions.iter().map(|s| s.as_ptr()).collect();

            let parameters = match custom_parameters {
                Some(ref value) if !value.is_empty() => Some(tgcalls::make_string(value)?),
                _ => None,
            };

            check(tgcalls::ntg_connect_p2p(
                self.handle(),
                self.peer_id,
                if c_servers.is_empty() { ptr::null() } else { c_servers.as_ptr() },
                c_servers.len(),
                if c_versions.is_empty() { ptr::null() } else { c_versions.as_ptr() },
                c_versions.len(),
                p2p_allowed,
                parameters.as_ref().map_or(ptr::null(), |s| s.as_ptr())
            ), "ntg_connect_p2p")?;

            Ok(true)
        }
    }

    pub fn send_signaling_data(&self, data: Binary<u8>) -> PhpResult<bool> {
        unsafe {
            check(tgcalls::ntg_send_signaling_data(
                self.handle(),
                self.peer_id,
                tgcalls::bytes_pointer(&data),
                data.len()
            ), "ntg_send_signaling_data")?;

            Ok(true)
        }
    }

    pub fn init_presentation(&self) -> PhpResult<String> {
        unsafe {
            let mut out_buffer: *mut c_char = ptr::null_mut();

            check(tgcalls::ntg_init_presentation(self.handle(), self.peer_id, &mut out_buffer), "ntg_init_presentation")?;

            Ok(Self::take_string(out_buffer))
        }
    }

    #[php(defaults(user_id = 0))]
    pub fn add_incoming_video(
        &self,
        endpoint: String,
        ssrc_groups: &Zval,
        user_id: i64
    ) -> PhpResult<u32> {
        unsafe {
            let c_endpoint = tgcalls::make_string(&endpoint)?;

            let mut semantics: Vec<CString> = Vec::new();
            let mut sources: Vec<Vec<u32>> = Vec::new();

            if let Some(arr) = ssrc_groups.array() {
                for (_, val) in arr.iter() {
                    let group = val.try_extract::<ClassRef<tgcalls::SsrcGroup>>()?;

                    semantics.push(tgcalls::make_string(&group.semantics)?);
                    sources.push(group.ssrcs.iter().map(|&x| x as u32).collect());
                }
            }

            let c_ssrc_groups: Vec<tgcalls::ntg_ssrc_group_struct> = semantics.iter().zip(sources.iter()).map(|(name, ssrcs)| tgcalls::ntg_ssrc_group_struct {
                semantics: name.as_ptr() as *mut c_char,
                ssrcs: if ssrcs.is_empty() { ptr::null_mut() } else { ssrcs.as_ptr() as *mut u32 },
                ssrcs_len: ssrcs.len(),
            }).collect();

            let mut out_buffer: u32 = 0;

            check(tgcalls::ntg_add_incoming_video(
                self.handle(),
                self.peer_id,
                user_id,
                c_endpoint.as_ptr(),
                if c_ssrc_groups.is_empty() { ptr::null() } else { c_ssrc_groups.as_ptr() },
                c_ssrc_groups.len(),
                &mut out_buffer
            ), "ntg_add_incoming_video")?;

            Ok(out_buffer)
        }
    }

    pub fn remove_incoming_video(&self, endpoint: String) -> PhpResult<bool> {
        unsafe {
            let c_endpoint = tgcalls::make_string(&endpoint)?;

            let mut removed = false;

            check(tgcalls::ntg_remove_incoming_video(self.handle(), self.peer_id, c_endpoint.as_ptr(), &mut removed), "ntg_remove_incoming_video")?;

            Ok(removed)
        }
    }

    pub fn update_audio_ssrc_mappings(&self, mappings: &Zval) -> PhpResult<bool> {
        unsafe {
            let mut c_mappings: Vec<tgcalls::ntg_ssrc_mapping_struct> = Vec::new();

            if let Some(arr) = mappings.array() {
                for (_, val) in arr.iter() {
                    let mapping = val.try_extract::<ClassRef<tgcalls::SsrcMapping>>()?;

                    c_mappings.push(tgcalls::ntg_ssrc_mapping_struct {
                        user_id: mapping.user_id,
                        ssrc: mapping.ssrc as i32,
                    });
                }
            }

            check(tgcalls::ntg_update_audio_ssrc_mappings(
                self.handle(),
                self.peer_id,
                if c_mappings.is_empty() { ptr::null() } else { c_mappings.as_ptr() },
                c_mappings.len()
            ), "ntg_update_audio_ssrc_mappings")?;

            Ok(true)
        }
    }

    pub fn init_conference(&self, user_id: i64, last_block: Option<Binary<u8>>) -> PhpResult<tgcalls::ConferenceJoinParams> {
        unsafe {
            let mut params = tgcalls::ntg_conference_join_params_struct {
                payload: ptr::null_mut(),
                public_key: ptr::null_mut(),
                public_key_len: 0,
                block: ptr::null_mut(),
                block_len: 0,
            };

            let (block_ptr, block_len) = if let Some(ref bin) = last_block {
                (tgcalls::bytes_pointer(bin), bin.len())
            } else {
                (ptr::null(), 0)
            };

            check(tgcalls::ntg_init_conference(
                self.handle(),
                self.peer_id,
                user_id,
                block_ptr,
                block_len,
                &mut params
            ), "ntg_init_conference")?;

            let result = tgcalls::ConferenceJoinParams {
                payload: tgcalls::read_string(params.payload),
                public_key: tgcalls::read_bytes(params.public_key, params.public_key_len),
                block: tgcalls::read_bytes(params.block, params.block_len),
            };

            tgcalls::ntg_conference_join_params_free(&mut params);

            Ok(result)
        }
    }

    #[php(defaults(from_short_poll = false))]
    pub fn apply_blocks(
        &self,
        subchain: i32,
        next_offset: i32,
        blocks: Vec<Binary<u8>>,
        from_short_poll: bool
    ) -> PhpResult<bool> {
        unsafe {
            let c_blocks: Vec<tgcalls::ntg_bytes_struct> = blocks.iter().map(|block| tgcalls::ntg_bytes_struct {
                data: tgcalls::bytes_pointer(block) as *mut u8,
                len: block.len(),
            }).collect();

            check(tgcalls::ntg_apply_blocks(
                self.handle(),
                self.peer_id,
                subchain,
                next_offset,
                if c_blocks.is_empty() { ptr::null() } else { c_blocks.as_ptr() },
                c_blocks.len(),
                from_short_poll
            ), "ntg_apply_blocks")?;

            Ok(true)
        }
    }

    pub fn finish_subchain_request(&self, subchain: i32) -> PhpResult<bool> {
        unsafe {
            check(tgcalls::ntg_finish_subchain_request(self.handle(), self.peer_id, subchain), "ntg_finish_subchain_request")?;

            Ok(true)
        }
    }

    pub fn send_external_frame(
        &self,
        device: tgcalls::ntg_stream_device_enum,
        frame: Binary<u8>,
        frame_data: &tgcalls::FrameData
    ) -> PhpResult<bool> {
        unsafe {
            let data = tgcalls::ntg_frame_data_struct {
                absolute_capture_timestamp_ms: frame_data.absolute_capture_timestamp_ms,
                rotation: tgcalls::rotation_from_degrees(frame_data.rotation),
                width: frame_data.width,
                height: frame_data.height,
            };

            check(tgcalls::ntg_send_external_frame(
                self.handle(),
                self.peer_id,
                device as c_int,
                tgcalls::bytes_pointer(&frame),
                frame.len(),
                data
            ), "ntg_send_external_frame")?;

            Ok(true)
        }
    }

    pub fn send_broadcast_timestamp(&self, timestamp: i64) -> PhpResult<bool> {
        unsafe {
            check(tgcalls::ntg_send_broadcast_timestamp(self.handle(), self.peer_id, timestamp), "ntg_send_broadcast_timestamp")?;

            Ok(true)
        }
    }

    pub fn send_broadcast_part(
        &self,
        segment_id: i64,
        part_id: i32,
        status: tgcalls::ntg_media_segment_part_status_enum,
        quality_update: bool,
        frame: Binary<u8>
    ) -> PhpResult<bool> {
        unsafe {
            check(tgcalls::ntg_send_broadcast_part(
                self.handle(),
                self.peer_id,
                segment_id,
                part_id,
                status as c_int,
                quality_update,
                tgcalls::bytes_pointer(&frame),
                frame.len()
            ), "ntg_send_broadcast_part")?;

            Ok(true)
        }
    }

    #[php(defaults(presentation = false))]
    pub fn stop(&self, presentation: bool) -> PhpResult<bool> {
        unsafe {
            if presentation {
                check(tgcalls::ntg_stop_presentation(self.handle(), self.peer_id), "ntg_stop_presentation")?;
            } else {
                check(tgcalls::ntg_stop(self.handle(), self.peer_id), "ntg_stop")?;
            }

            Ok(true)
        }
    }

    pub fn pause(&self) -> PhpResult<bool> {
        self.toggle(tgcalls::ntg_pause, "ntg_pause")
    }

    pub fn resume(&self) -> PhpResult<bool> {
        self.toggle(tgcalls::ntg_resume, "ntg_resume")
    }

    pub fn mute(&self) -> PhpResult<bool> {
        self.toggle(tgcalls::ntg_mute, "ntg_mute")
    }

    pub fn unmute(&self) -> PhpResult<bool> {
        self.toggle(tgcalls::ntg_unmute, "ntg_unmute")
    }

    pub fn cpu(&self) -> PhpResult<f64> {
        unsafe {
            let mut cpu_val: f64 = 0.0;

            check(tgcalls::ntg_cpu_usage(self.handle(), &mut cpu_val), "ntg_cpu_usage")?;

            Ok(cpu_val)
        }
    }

    pub fn connection_mode(&self) -> PhpResult<tgcalls::ntg_connection_mode_enum> {
        unsafe {
            let mut out_mode: c_int = 0;

            check(tgcalls::ntg_get_connection_mode(self.handle(), self.peer_id, &mut out_mode), "ntg_get_connection_mode")?;

            tgcalls::ntg_connection_mode_enum::from_raw(out_mode).ok_or_else(|| PhpException::from_message(format!("Unknown connection mode : {}", out_mode)))
        }
    }

    pub fn call_type(&self) -> PhpResult<tgcalls::ntg_call_type_enum> {
        unsafe {
            let mut out_type: c_int = 0;

            check(tgcalls::ntg_get_call_type(self.handle(), self.peer_id, &mut out_type), "ntg_get_call_type")?;

            tgcalls::ntg_call_type_enum::from_raw(out_type).ok_or_else(|| PhpException::from_message(format!("Unknown call type : {}", out_type)))
        }
    }

    pub fn emojis_fingerprint(&self) -> PhpResult<String> {
        unsafe {
            let mut out_buffer: *mut c_char = ptr::null_mut();

            check(tgcalls::ntg_get_emojis_fingerprint(self.handle(), self.peer_id, &mut out_buffer), "ntg_get_emojis_fingerprint")?;

            Ok(Self::take_string(out_buffer))
        }
    }

    pub fn calls(&self) -> PhpResult<Vec<tgcalls::CallInfo>> {
        unsafe {
            let mut out_buffer: *mut tgcalls::ntg_call_info_entry_struct = ptr::null_mut();

            let mut out_size: size_t = 0;

            check(tgcalls::ntg_calls(self.handle(), &mut out_buffer, &mut out_size), "ntg_calls")?;

            let mut calls = Vec::new();

            if !out_buffer.is_null() {
                for entry in std::slice::from_raw_parts(out_buffer, out_size) {
                    let idling = tgcalls::ntg_stream_status_enum::NTG_STREAM_STATUS_IDLING;

                    calls.push(tgcalls::CallInfo {
                        chat_id: entry.key,
                        capture: tgcalls::ntg_stream_status_enum::from_raw(entry.value.capture).unwrap_or(idling),
                        playback: tgcalls::ntg_stream_status_enum::from_raw(entry.value.playback).unwrap_or(idling),
                    });
                }

                tgcalls::ntg_call_info_entry_free(out_buffer, out_size);
            }

            Ok(calls)
        }
    }

    pub fn time(&self, stream_mode: tgcalls::ntg_stream_mode_enum) -> PhpResult<i64> {
        unsafe {
            let mut out_time: u64 = 0;

            check(tgcalls::ntg_time(self.handle(), self.peer_id, stream_mode as c_int, &mut out_time), "ntg_time")?;

            Ok(out_time as i64)
        }
    }

    pub fn state(&self) -> PhpResult<tgcalls::MediaState> {
        unsafe {
            let mut state = tgcalls::ntg_media_state_struct {
                muted: false,
                video_paused: false,
                video_stopped: false,
                presentation_paused: false,
                presentation_stopped: false,
            };

            check(tgcalls::ntg_get_state(self.handle(), self.peer_id, &mut state), "ntg_get_state")?;

            Ok(tgcalls::MediaState {
                muted: state.muted,
                video_paused: state.video_paused,
                video_stopped: state.video_stopped,
                presentation_paused: state.presentation_paused,
                presentation_stopped: state.presentation_stopped,
            })
        }
    }
}

#[php_class]
pub struct TgcallsEvents {
    instance: Arc<Instance>,
    php_socket: UnixStream,
    sender: Arc<helper::EventSender>,
}

impl TgcallsEvents {
    fn handle(&self) -> *mut tgcalls::ntg_instance_struct {
        self.instance.handle
    }

    fn user_data(&self) -> *mut c_void {
        Arc::as_ptr(&self.sender) as *mut c_void
    }

    fn spawn_event_worker(mut socket: tokio::net::UnixStream, mut rx: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>) {
        RUNTIME.spawn(async move {
            while let Some(packet) = rx.recv().await {
                if socket.write_all(&packet).await.is_err() {
                    break;
                }
            }
        });
    }
}

#[php_impl]
#[php(change_method_case = "snake_case")]
impl TgcallsEvents {

    pub fn __construct(client: &TgcallsClient) -> PhpResult<Self> {
        let _guard = RUNTIME.enter();

        let (rust_os_sock, php_os_sock) = UnixStream::pair().map_err(|e| PhpException::from_message(e.to_string()))?;

        rust_os_sock.set_nonblocking(true).map_err(|e| PhpException::from_message(e.to_string()))?;
        php_os_sock.set_nonblocking(true).map_err(|e| PhpException::from_message(e.to_string()))?;

        let rust_sock = tokio::net::UnixStream::from_std(rust_os_sock).map_err(|e| PhpException::from_message(e.to_string()))?;

        let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();

        Self::spawn_event_worker(rust_sock, rx);

        let sender = Arc::new(tx);

        client.instance.senders.lock().unwrap().push(sender.clone());

        Ok(Self {
            instance: client.instance.clone(),
            php_socket: php_os_sock,
            sender,
        })
    }

    pub fn enable_stream_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_stream_end_callback(self.handle(), Some(helper::proxy_on_stream), self.user_data())
        }
    }

    pub fn enable_upgrade_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_upgrade_callback(self.handle(), Some(helper::proxy_on_upgrade), self.user_data())
        }
    }

    pub fn enable_connection_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_connection_change_callback(self.handle(), Some(helper::proxy_on_connection), self.user_data())
        }
    }

    pub fn enable_signaling_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_signaling_data_callback(self.handle(), Some(helper::proxy_on_signaling_data), self.user_data())
        }
    }

    pub fn enable_frame_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_frames_callback(self.handle(), Some(helper::proxy_on_frame), self.user_data())
        }
    }

    pub fn enable_remote_source_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_remote_source_change_callback(self.handle(), Some(helper::proxy_on_remote_source), self.user_data())
        }
    }

    pub fn enable_broadcast_timestamp_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_request_broadcast_timestamp_callback(self.handle(), Some(helper::proxy_on_broadcast_timestamp), self.user_data())
        }
    }

    pub fn enable_broadcast_part_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_request_broadcast_part_callback(self.handle(), Some(helper::proxy_on_broadcast_part), self.user_data())
        }
    }

    pub fn enable_emojis_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_update_emojis_callback(self.handle(), Some(helper::proxy_on_emojis), self.user_data())
        }
    }

    pub fn enable_participants_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_request_participants_callback(self.handle(), Some(helper::proxy_on_participants), self.user_data())
        }
    }

    pub fn enable_outbound_block_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_outbound_block_callback(self.handle(), Some(helper::proxy_on_outbound_block), self.user_data())
        }
    }

    pub fn enable_subchain_request_updates(&self) -> i32 {
        unsafe {
            tgcalls::ntg_on_subchain_request_callback(self.handle(), Some(helper::proxy_on_subchain_request), self.user_data())
        }
    }

    pub fn get_fd(&self) -> i32 {
        self.php_socket.as_raw_fd()
    }
}

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module
        .constant(wrap_constant!(PHP_TGCALLS_VERSION))
        .function(wrap_function!(tgcalls_get_protocol))
        .function(wrap_function!(tgcalls_get_version))
        .function(wrap_function!(tgcalls_get_media_devices))
        .function(wrap_function!(tgcalls_enable_glib_loop))
        .function(wrap_function!(tgcalls_set_log_level))
        .function(wrap_function!(tgcalls_ping))
        .class::<TgcallsClient>()
        .class::<TgcallsEvents>()
        .class::<tgcalls::NetworkInfo>()
        .class::<tgcalls::AudioDescription>()
        .class::<tgcalls::VideoDescription>()
        .class::<tgcalls::MediaDescription>()
        .class::<tgcalls::CallInfo>()
        .class::<tgcalls::MediaState>()
        .class::<tgcalls::RtcServer>()
        .class::<tgcalls::Protocol>()
        .class::<tgcalls::DhConfig>()
        .class::<tgcalls::FrameData>()
        .class::<tgcalls::RemoteSource>()
        .class::<tgcalls::SsrcGroup>()
        .class::<tgcalls::SsrcMapping>()
        .class::<tgcalls::DeviceInfo>()
        .class::<tgcalls::MediaDevices>()
        .class::<tgcalls::Frame>()
        .class::<tgcalls::SegmentPartRequest>()
        .class::<tgcalls::AuthParams>()
        .class::<tgcalls::ConferenceJoinParams>()
        .class::<tgcalls::LogMessage>()
        .enumeration::<tgcalls::ntg_result_enum>()
        .enumeration::<tgcalls::ntg_media_source_enum>()
        .enumeration::<tgcalls::ntg_stream_device_enum>()
        .enumeration::<tgcalls::ntg_stream_mode_enum>()
        .enumeration::<tgcalls::ntg_stream_type_enum>()
        .enumeration::<tgcalls::ntg_stream_status_enum>()
        .enumeration::<tgcalls::ntg_connection_state_enum>()
        .enumeration::<tgcalls::ntg_connection_kind_enum>()
        .enumeration::<tgcalls::ntg_call_type_enum>()
        .enumeration::<tgcalls::ntg_media_segment_quality_enum>()
        .enumeration::<tgcalls::ntg_media_segment_part_status_enum>()
        .enumeration::<tgcalls::ntg_connection_mode_enum>()
        .enumeration::<tgcalls::ntg_log_level_enum>()
        .enumeration::<tgcalls::ntg_log_source_enum>()
}