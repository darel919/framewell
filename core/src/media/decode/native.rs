//! Hardware video decode through NDK MediaExtractor and MediaCodec. The codec runs on the
//! device's own decoder (the hardware block where the vendor has one). Output is read back to
//! the CPU and converted to RGBA by `yuv`. Zero-copy output through a Surface or
//! AHardwareBuffer is the next step; this path is the one that is verified first.

use super::yuv::{Plane, Yuv420, to_rgba};
use crate::render::blend::Rgba;
use ndk_sys as ndk;
use std::ffi::{CStr, CString};
use std::fmt;
use std::os::fd::RawFd;
use std::ptr;

const TIMEOUT_US: i64 = 10_000;
/// `COLOR_FormatYUV420Planar` (I420).
const COLOR_YUV420_PLANAR: i32 = 19;
/// `COLOR_FormatYUV420SemiPlanar` (NV12).
const COLOR_YUV420_SEMI_PLANAR: i32 = 21;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    Open(i32),
    NoVideoTrack,
    Track(i32),
    Codec(String),
    Configure(i32),
    Start(i32),
    Input(i32),
    Output(i32),
    UnsupportedOutput(i32),
    Layout(String),
    Missing(&'static str),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(code) => write!(
                formatter,
                "MediaExtractor could not open the file (status {code})"
            ),
            Self::NoVideoTrack => write!(formatter, "the file has no video track"),
            Self::Track(code) => write!(
                formatter,
                "selecting the video track failed (status {code})"
            ),
            Self::Codec(mime) => write!(formatter, "no decoder for {mime} on this device"),
            Self::Configure(code) => {
                write!(formatter, "the decoder rejected its format (status {code})")
            }
            Self::Start(code) => write!(formatter, "the decoder did not start (status {code})"),
            Self::Input(code) => write!(formatter, "queueing input failed (status {code})"),
            Self::Output(code) => write!(formatter, "reading output failed (status {code})"),
            Self::UnsupportedOutput(format) => {
                write!(
                    formatter,
                    "the decoder outputs colour format {format}, which is not handled yet"
                )
            }
            Self::Layout(detail) => write!(formatter, "output layout is invalid: {detail}"),
            Self::Missing(key) => write!(formatter, "the track format has no {key}"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// One decoded frame, RGBA straight alpha, row-major.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub presentation_us: i64,
    pub pixels: Vec<Rgba>,
}

pub struct VideoDecoder {
    extractor: *mut ndk::AMediaExtractor,
    codec: *mut ndk::AMediaCodec,
    input_done: bool,
    output_done: bool,
    duration_us: i64,
}

// The decoder owns raw NDK handles and is used from one thread at a time.
unsafe impl Send for VideoDecoder {}

impl VideoDecoder {
    /// Opens a clip from an open file descriptor. The caller keeps ownership of `fd` and must
    /// keep it open for the life of the decoder.
    pub fn open(fd: RawFd, offset: i64, length: i64) -> Result<Self, DecodeError> {
        let extractor = unsafe { ndk::AMediaExtractor_new() };
        if extractor.is_null() {
            return Err(DecodeError::Missing("extractor"));
        }
        let status = unsafe { ndk::AMediaExtractor_setDataSourceFd(extractor, fd, offset, length) };
        if status != ndk::media_status_t::AMEDIA_OK {
            unsafe { ndk::AMediaExtractor_delete(extractor) };
            return Err(DecodeError::Open(status.0));
        }
        match Self::configure(extractor) {
            Ok((codec, duration_us)) => Ok(Self {
                extractor,
                codec,
                input_done: false,
                output_done: false,
                duration_us,
            }),
            Err(error) => {
                unsafe { ndk::AMediaExtractor_delete(extractor) };
                Err(error)
            }
        }
    }

    fn configure(
        extractor: *mut ndk::AMediaExtractor,
    ) -> Result<(*mut ndk::AMediaCodec, i64), DecodeError> {
        let count = unsafe { ndk::AMediaExtractor_getTrackCount(extractor) };
        let mut found = None;
        for index in 0..count {
            let format = unsafe { ndk::AMediaExtractor_getTrackFormat(extractor, index) };
            if format.is_null() {
                continue;
            }
            let mime = string_key(format, "mime");
            let duration = int64_key(format, "durationUs").unwrap_or(0);
            let is_video = mime.as_deref().is_some_and(|m| m.starts_with("video/"));
            if is_video {
                found = Some((index, format, mime.unwrap_or_default(), duration));
                break;
            }
            unsafe { ndk::AMediaFormat_delete(format) };
        }
        let (index, format, mime, duration_us) = found.ok_or(DecodeError::NoVideoTrack)?;
        let result = Self::start_codec(extractor, index, format, &mime, duration_us);
        unsafe { ndk::AMediaFormat_delete(format) };
        result
    }

    fn start_codec(
        extractor: *mut ndk::AMediaExtractor,
        index: usize,
        format: *mut ndk::AMediaFormat,
        mime: &str,
        duration_us: i64,
    ) -> Result<(*mut ndk::AMediaCodec, i64), DecodeError> {
        let status = unsafe { ndk::AMediaExtractor_selectTrack(extractor, index) };
        if status != ndk::media_status_t::AMEDIA_OK {
            return Err(DecodeError::Track(status.0));
        }
        let mime_c = CString::new(mime).map_err(|_| DecodeError::Codec(mime.to_owned()))?;
        let codec = unsafe { ndk::AMediaCodec_createDecoderByType(mime_c.as_ptr()) };
        if codec.is_null() {
            return Err(DecodeError::Codec(mime.to_owned()));
        }
        // No output Surface: frames come back to the CPU.
        let configure = unsafe {
            ndk::AMediaCodec_configure(codec, format, ptr::null_mut(), ptr::null_mut(), 0)
        };
        if configure != ndk::media_status_t::AMEDIA_OK {
            unsafe { ndk::AMediaCodec_delete(codec) };
            return Err(DecodeError::Configure(configure.0));
        }
        let start = unsafe { ndk::AMediaCodec_start(codec) };
        if start != ndk::media_status_t::AMEDIA_OK {
            unsafe { ndk::AMediaCodec_delete(codec) };
            return Err(DecodeError::Start(start.0));
        }
        Ok((codec, duration_us))
    }

    pub fn duration_us(&self) -> i64 {
        self.duration_us
    }

    /// Moves the decoder to the sync sample at or before `position_us`. Frames before the
    /// requested time can still come out after this; callers drop those by timestamp.
    pub fn seek_us(&mut self, position_us: i64) -> Result<(), DecodeError> {
        let flush = unsafe { ndk::AMediaCodec_flush(self.codec) };
        if flush != ndk::media_status_t::AMEDIA_OK {
            return Err(DecodeError::Output(flush.0));
        }
        let seek = unsafe {
            ndk::AMediaExtractor_seekTo(
                self.extractor,
                position_us,
                ndk::SeekMode::AMEDIAEXTRACTOR_SEEK_PREVIOUS_SYNC,
            )
        };
        if seek != ndk::media_status_t::AMEDIA_OK {
            return Err(DecodeError::Input(seek.0));
        }
        self.input_done = false;
        self.output_done = false;
        Ok(())
    }

    /// Returns the next decoded frame, or `None` at the end of the stream.
    pub fn next_frame(&mut self) -> Result<Option<Frame>, DecodeError> {
        let mut info = ndk::AMediaCodecBufferInfo {
            offset: 0,
            size: 0,
            presentationTimeUs: 0,
            flags: 0,
        };
        let mut layout: Option<Layout> = None;
        while !self.output_done {
            if !self.input_done {
                self.feed_one()?;
            }
            let out =
                unsafe { ndk::AMediaCodec_dequeueOutputBuffer(self.codec, &mut info, TIMEOUT_US) };
            if out >= 0 {
                let index = out as usize;
                let end = info.flags & ndk::AMEDIACODEC_BUFFER_FLAG_END_OF_STREAM != 0;
                if info.size > 0 {
                    let layout =
                        layout.ok_or(DecodeError::Layout("no output format yet".into()))?;
                    let frame = read_frame(self.codec, index, &info, &layout)?;
                    unsafe { ndk::AMediaCodec_releaseOutputBuffer(self.codec, index, false) };
                    if end {
                        self.output_done = true;
                    }
                    return Ok(Some(frame));
                }
                unsafe { ndk::AMediaCodec_releaseOutputBuffer(self.codec, index, false) };
                if end {
                    self.output_done = true;
                }
            } else if out == ndk::AMEDIACODEC_INFO_OUTPUT_FORMAT_CHANGED as isize {
                let format = unsafe { ndk::AMediaCodec_getOutputFormat(self.codec) };
                let parsed = Layout::from_format(format);
                unsafe { ndk::AMediaFormat_delete(format) };
                layout = Some(parsed?);
            } else if out == ndk::AMEDIACODEC_INFO_TRY_AGAIN_LATER as isize
                || out == ndk::AMEDIACODEC_INFO_OUTPUT_BUFFERS_CHANGED as isize
            {
                continue;
            } else {
                return Err(DecodeError::Output(out as i32));
            }
        }
        Ok(None)
    }

    fn feed_one(&mut self) -> Result<(), DecodeError> {
        let index = unsafe { ndk::AMediaCodec_dequeueInputBuffer(self.codec, TIMEOUT_US) };
        if index < 0 {
            return Ok(());
        }
        let index = index as usize;
        let mut capacity = 0usize;
        let buffer = unsafe { ndk::AMediaCodec_getInputBuffer(self.codec, index, &mut capacity) };
        if buffer.is_null() {
            return Err(DecodeError::Input(-1));
        }
        let read = unsafe { ndk::AMediaExtractor_readSampleData(self.extractor, buffer, capacity) };
        if read < 0 {
            let queued = unsafe {
                ndk::AMediaCodec_queueInputBuffer(
                    self.codec,
                    index,
                    0,
                    0,
                    0,
                    ndk::AMEDIACODEC_BUFFER_FLAG_END_OF_STREAM,
                )
            };
            self.input_done = true;
            return check(queued).map_err(DecodeError::Input);
        }
        let time = unsafe { ndk::AMediaExtractor_getSampleTime(self.extractor) }.max(0) as u64;
        let flags = unsafe { ndk::AMediaExtractor_getSampleFlags(self.extractor) };
        let codec_flags = if flags & ndk::AMEDIAEXTRACTOR_SAMPLE_FLAG_SYNC != 0 {
            ndk::AMEDIACODEC_BUFFER_FLAG_KEY_FRAME
        } else {
            0
        };
        let queued = unsafe {
            ndk::AMediaCodec_queueInputBuffer(
                self.codec,
                index,
                0,
                read as usize,
                time,
                codec_flags,
            )
        };
        check(queued).map_err(DecodeError::Input)?;
        unsafe { ndk::AMediaExtractor_advance(self.extractor) };
        Ok(())
    }
}

impl Drop for VideoDecoder {
    fn drop(&mut self) {
        unsafe {
            ndk::AMediaCodec_stop(self.codec);
            ndk::AMediaCodec_delete(self.codec);
            ndk::AMediaExtractor_delete(self.extractor);
        }
    }
}

fn check(status: ndk::media_status_t) -> Result<(), i32> {
    if status == ndk::media_status_t::AMEDIA_OK {
        Ok(())
    } else {
        Err(status.0)
    }
}

/// Plane geometry of one decoded picture, read from the codec's output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Layout {
    width: usize,
    height: usize,
    stride: usize,
    slice_height: usize,
    crop_left: usize,
    crop_top: usize,
    color_format: i32,
}

impl Layout {
    fn from_format(format: *mut ndk::AMediaFormat) -> Result<Self, DecodeError> {
        if format.is_null() {
            return Err(DecodeError::Missing("output format"));
        }
        let color_format =
            int32_key(format, "color-format").ok_or(DecodeError::Missing("color-format"))?;
        let width = int32_key(format, "width").ok_or(DecodeError::Missing("width"))?;
        let height = int32_key(format, "height").ok_or(DecodeError::Missing("height"))?;
        let stride = int32_key(format, "stride").unwrap_or(width);
        let slice_height = int32_key(format, "slice-height").unwrap_or(height);
        let crop_left = int32_key(format, "crop-left").unwrap_or(0);
        let crop_top = int32_key(format, "crop-top").unwrap_or(0);
        let crop_right = int32_key(format, "crop-right").unwrap_or(width - 1);
        let crop_bottom = int32_key(format, "crop-bottom").unwrap_or(height - 1);
        let visible_w = crop_right - crop_left + 1;
        let visible_h = crop_bottom - crop_top + 1;
        if visible_w <= 0 || visible_h <= 0 || stride < width || slice_height < height {
            return Err(DecodeError::Layout(format!(
                "{width}x{height} stride {stride} slice {slice_height}"
            )));
        }
        Ok(Self {
            width: visible_w as usize,
            height: visible_h as usize,
            stride: stride as usize,
            slice_height: slice_height as usize,
            crop_left: crop_left as usize,
            crop_top: crop_top as usize,
            color_format,
        })
    }
}

fn read_frame(
    codec: *mut ndk::AMediaCodec,
    index: usize,
    info: &ndk::AMediaCodecBufferInfo,
    layout: &Layout,
) -> Result<Frame, DecodeError> {
    let mut size = 0usize;
    let base = unsafe { ndk::AMediaCodec_getOutputBuffer(codec, index, &mut size) };
    if base.is_null() {
        return Err(DecodeError::Output(-1));
    }
    let start = info.offset.max(0) as usize;
    let end = start + info.size.max(0) as usize;
    if end > size {
        return Err(DecodeError::Layout(format!("buffer {end} past {size}")));
    }
    let bytes = unsafe { std::slice::from_raw_parts(base.add(start), end - start) };
    let frame = picture(bytes, layout)?;
    Ok(Frame {
        width: layout.width,
        height: layout.height,
        presentation_us: info.presentationTimeUs,
        pixels: frame,
    })
}

fn picture(bytes: &[u8], layout: &Layout) -> Result<Vec<Rgba>, DecodeError> {
    let (stride, slice) = (layout.stride, layout.slice_height);
    let uv_stride = stride / 2;
    let uv_slice = slice / 2;
    let luma_bytes = stride * slice;
    let (u, v) = match layout.color_format {
        COLOR_YUV420_PLANAR => {
            let u_len = uv_stride * uv_slice;
            (
                Plane {
                    data: bytes.get(luma_bytes..).unwrap_or(&[]),
                    row_stride: uv_stride,
                    pixel_stride: 1,
                },
                Plane {
                    data: bytes.get(luma_bytes + u_len..).unwrap_or(&[]),
                    row_stride: uv_stride,
                    pixel_stride: 1,
                },
            )
        }
        COLOR_YUV420_SEMI_PLANAR => (
            Plane {
                data: bytes.get(luma_bytes..).unwrap_or(&[]),
                row_stride: stride,
                pixel_stride: 2,
            },
            Plane {
                data: bytes.get(luma_bytes + 1..).unwrap_or(&[]),
                row_stride: stride,
                pixel_stride: 2,
            },
        ),
        other => return Err(DecodeError::UnsupportedOutput(other)),
    };
    let y = Plane {
        data: bytes,
        row_stride: stride,
        pixel_stride: 1,
    };
    // Crop by offsetting the planes, so the converter sees the visible picture only.
    let crop_y = layout.crop_top * stride + layout.crop_left;
    let crop_uv_row = (layout.crop_top / 2) * u.row_stride;
    let crop_uv_col = (layout.crop_left / 2) * u.pixel_stride;
    let cropped = Yuv420 {
        width: layout.width,
        height: layout.height,
        y: skip(y, crop_y),
        u: skip(u, crop_uv_row + crop_uv_col),
        v: skip(v, crop_uv_row + crop_uv_col),
    };
    to_rgba(&cropped).map_err(|error| DecodeError::Layout(error.to_string()))
}

/// Starts a plane `by` bytes into its buffer.
fn skip(plane: Plane<'_>, by: usize) -> Plane<'_> {
    Plane {
        data: plane.data.get(by..).unwrap_or(&[]),
        ..plane
    }
}

fn string_key(format: *mut ndk::AMediaFormat, key: &str) -> Option<String> {
    let key = CString::new(key).ok()?;
    let mut out: *const std::os::raw::c_char = ptr::null();
    if unsafe { ndk::AMediaFormat_getString(format, key.as_ptr(), &mut out) } && !out.is_null() {
        Some(
            unsafe { CStr::from_ptr(out) }
                .to_string_lossy()
                .into_owned(),
        )
    } else {
        None
    }
}

fn int32_key(format: *mut ndk::AMediaFormat, key: &str) -> Option<i32> {
    let key = CString::new(key).ok()?;
    let mut out = 0i32;
    if unsafe { ndk::AMediaFormat_getInt32(format, key.as_ptr(), &mut out) } {
        Some(out)
    } else {
        None
    }
}

fn int64_key(format: *mut ndk::AMediaFormat, key: &str) -> Option<i64> {
    let key = CString::new(key).ok()?;
    let mut out = 0i64;
    if unsafe { ndk::AMediaFormat_getInt64(format, key.as_ptr(), &mut out) } {
        Some(out)
    } else {
        None
    }
}
