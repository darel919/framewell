use std::ffi::c_char;

pub enum AMediaExtractor {}
pub enum AMediaFormat {}
pub enum AMediaCodec {}
pub enum AMediaCrypto {}
pub enum ANativeWindow {}

#[repr(C)]
pub struct AMediaCodecBufferInfo {
    pub offset: i32,
    pub size: i32,
    pub presentation_time_us: i64,
    pub flags: u32,
}

pub const MEDIA_OK: i32 = 0;
pub const SEEK_PREVIOUS_SYNC: i32 = 0;
pub const OUTPUT_FORMAT_CHANGED: isize = -2;
pub const BUFFER_FLAG_END_OF_STREAM: u32 = 4;

#[link(name = "mediandk")]
unsafe extern "C" {
    #[link_name = "AMediaExtractor_new"]
    pub fn extractor_new() -> *mut AMediaExtractor;
    #[link_name = "AMediaExtractor_delete"]
    pub fn extractor_delete(extractor: *mut AMediaExtractor) -> i32;
    #[link_name = "AMediaExtractor_setDataSourceFd"]
    pub fn extractor_set_data_source_fd(
        extractor: *mut AMediaExtractor,
        fd: i32,
        offset: i64,
        length: i64,
    ) -> i32;
    #[link_name = "AMediaExtractor_getTrackCount"]
    pub fn extractor_track_count(extractor: *mut AMediaExtractor) -> usize;
    #[link_name = "AMediaExtractor_getTrackFormat"]
    pub fn extractor_track_format(
        extractor: *mut AMediaExtractor,
        index: usize,
    ) -> *mut AMediaFormat;
    #[link_name = "AMediaExtractor_selectTrack"]
    pub fn extractor_select_track(extractor: *mut AMediaExtractor, index: usize) -> i32;
    #[link_name = "AMediaExtractor_readSampleData"]
    pub fn extractor_read_sample_data(
        extractor: *mut AMediaExtractor,
        buffer: *mut u8,
        capacity: usize,
    ) -> isize;
    #[link_name = "AMediaExtractor_getSampleTime"]
    pub fn extractor_sample_time(extractor: *mut AMediaExtractor) -> i64;
    #[link_name = "AMediaExtractor_advance"]
    pub fn extractor_advance(extractor: *mut AMediaExtractor) -> bool;
    #[link_name = "AMediaExtractor_seekTo"]
    pub fn extractor_seek_to(extractor: *mut AMediaExtractor, position_us: i64, mode: i32) -> i32;

    #[link_name = "AMediaFormat_delete"]
    pub fn format_delete(format: *mut AMediaFormat) -> i32;
    #[link_name = "AMediaFormat_getInt32"]
    pub fn format_get_i32(format: *mut AMediaFormat, name: *const c_char, out: *mut i32) -> bool;
    #[link_name = "AMediaFormat_getInt64"]
    pub fn format_get_i64(format: *mut AMediaFormat, name: *const c_char, out: *mut i64) -> bool;
    #[link_name = "AMediaFormat_getString"]
    pub fn format_get_string(
        format: *mut AMediaFormat,
        name: *const c_char,
        out: *mut *const c_char,
    ) -> bool;
    #[link_name = "AMediaFormat_setInt32"]
    pub fn format_set_i32(format: *mut AMediaFormat, name: *const c_char, value: i32);

    #[link_name = "AMediaCodec_createDecoderByType"]
    pub fn codec_create_decoder(mime: *const c_char) -> *mut AMediaCodec;
    #[link_name = "AMediaCodec_configure"]
    pub fn codec_configure(
        codec: *mut AMediaCodec,
        format: *const AMediaFormat,
        surface: *mut ANativeWindow,
        crypto: *mut AMediaCrypto,
        flags: u32,
    ) -> i32;
    #[link_name = "AMediaCodec_start"]
    pub fn codec_start(codec: *mut AMediaCodec) -> i32;
    #[link_name = "AMediaCodec_stop"]
    pub fn codec_stop(codec: *mut AMediaCodec) -> i32;
    #[link_name = "AMediaCodec_delete"]
    pub fn codec_delete(codec: *mut AMediaCodec) -> i32;
    #[link_name = "AMediaCodec_dequeueInputBuffer"]
    pub fn codec_dequeue_input(codec: *mut AMediaCodec, timeout_us: i64) -> isize;
    #[link_name = "AMediaCodec_getInputBuffer"]
    pub fn codec_input_buffer(codec: *mut AMediaCodec, index: usize, size: *mut usize) -> *mut u8;
    #[link_name = "AMediaCodec_queueInputBuffer"]
    pub fn codec_queue_input(
        codec: *mut AMediaCodec,
        index: usize,
        offset: i64,
        size: usize,
        time_us: u64,
        flags: u32,
    ) -> i32;
    #[link_name = "AMediaCodec_dequeueOutputBuffer"]
    pub fn codec_dequeue_output(
        codec: *mut AMediaCodec,
        info: *mut AMediaCodecBufferInfo,
        timeout_us: i64,
    ) -> isize;
    #[link_name = "AMediaCodec_getOutputBuffer"]
    pub fn codec_output_buffer(codec: *mut AMediaCodec, index: usize, size: *mut usize) -> *mut u8;
    pub fn AMediaCodec_releaseOutputBufferAtTime(
        codec: *mut AMediaCodec,
        index: usize,
        timestamp_ns: i64,
    ) -> i32;
    #[link_name = "AMediaCodec_releaseOutputBuffer"]
    pub fn codec_release_output(codec: *mut AMediaCodec, index: usize, render: bool) -> i32;
    #[link_name = "AMediaCodec_getOutputFormat"]
    pub fn codec_output_format(codec: *mut AMediaCodec) -> *mut AMediaFormat;

    #[link_name = "AMEDIAFORMAT_KEY_WIDTH"]
    pub static KEY_WIDTH: *const c_char;
    #[link_name = "AMEDIAFORMAT_KEY_HEIGHT"]
    pub static KEY_HEIGHT: *const c_char;
    #[link_name = "AMEDIAFORMAT_KEY_MIME"]
    pub static KEY_MIME: *const c_char;
    #[link_name = "AMEDIAFORMAT_KEY_DURATION"]
    pub static KEY_DURATION: *const c_char;
    #[link_name = "AMEDIAFORMAT_KEY_SAMPLE_RATE"]
    pub static KEY_SAMPLE_RATE: *const c_char;
    #[link_name = "AMEDIAFORMAT_KEY_CHANNEL_COUNT"]
    pub static KEY_CHANNEL_COUNT: *const c_char;
    #[link_name = "AMEDIAFORMAT_KEY_PCM_ENCODING"]
    pub static KEY_PCM_ENCODING: *const c_char;
    #[link_name = "AMEDIAFORMAT_KEY_PROFILE"]
    pub static KEY_PROFILE: *const c_char;
    #[link_name = "AMEDIAFORMAT_KEY_COLOR_STANDARD"]
    pub static KEY_COLOR_STANDARD: *const c_char;
    #[link_name = "AMEDIAFORMAT_KEY_COLOR_TRANSFER"]
    pub static KEY_COLOR_TRANSFER: *const c_char;
    #[link_name = "AMEDIAFORMAT_KEY_COLOR_RANGE"]
    pub static KEY_COLOR_RANGE: *const c_char;
    #[link_name = "AMEDIAFORMAT_KEY_ROTATION"]
    pub static KEY_ROTATION: *const c_char;
}

pub enum AMediaMuxer {}

#[link(name = "mediandk")]
unsafe extern "C" {
    pub fn AMediaFormat_new() -> *mut AMediaFormat;
    pub fn AMediaFormat_setString(f: *mut AMediaFormat, key: *const c_char, value: *const c_char);
    pub fn AMediaFormat_setFloat(f: *mut AMediaFormat, key: *const c_char, value: f32);
    pub fn AMediaExtractor_getSampleFlags(e: *mut AMediaExtractor) -> u32;
    pub fn AMediaExtractor_getSampleSize(e: *mut AMediaExtractor) -> isize;
    pub fn AMediaCodec_flush(codec: *mut AMediaCodec) -> i32;
    pub fn AMediaCodec_createCodecByName(name: *const c_char) -> *mut AMediaCodec;
    pub fn AMediaCodec_createEncoderByType(mime: *const c_char) -> *mut AMediaCodec;
    pub fn AMediaCodec_getName(codec: *mut AMediaCodec, name: *mut *mut c_char) -> i32;
    pub fn AMediaCodec_releaseName(codec: *mut AMediaCodec, name: *mut c_char);
    pub fn AMediaCodec_getInputFormat(codec: *mut AMediaCodec) -> *mut AMediaFormat;
    pub fn AMediaCodec_createInputSurface(
        codec: *mut AMediaCodec,
        window: *mut *mut ANativeWindow,
    ) -> i32;
    pub fn AMediaCodec_signalEndOfInputStream(codec: *mut AMediaCodec) -> i32;
    pub fn AMediaMuxer_new(fd: i32, format: i32) -> *mut AMediaMuxer;
    pub fn AMediaMuxer_delete(muxer: *mut AMediaMuxer) -> i32;
    pub fn AMediaMuxer_addTrack(muxer: *mut AMediaMuxer, format: *const AMediaFormat) -> isize;
    pub fn AMediaMuxer_start(muxer: *mut AMediaMuxer) -> i32;
    pub fn AMediaMuxer_stop(muxer: *mut AMediaMuxer) -> i32;
    pub fn AMediaMuxer_writeSampleData(
        muxer: *mut AMediaMuxer,
        track: usize,
        data: *const u8,
        info: *const AMediaCodecBufferInfo,
    ) -> i32;
}

#[link(name = "mediandk")]
unsafe extern "C" {
    pub fn AMediaFormat_getBuffer(
        format: *mut AMediaFormat,
        key: *const c_char,
        data: *mut *mut u8,
        size: *mut usize,
    ) -> bool;
    pub fn AMediaFormat_getRect(
        format: *mut AMediaFormat,
        key: *const c_char,
        left: *mut i32,
        top: *mut i32,
        right: *mut i32,
        bottom: *mut i32,
    ) -> bool;
}
