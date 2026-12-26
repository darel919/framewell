use super::{AudioOut, Fill};
use std::ffi::{c_long, c_void};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

enum AAudioStreamBuilder {}
enum AAudioStream {}

type DataCallback = extern "C" fn(*mut AAudioStream, *mut c_void, *mut c_void, i32) -> i32;
type ErrorCallback = extern "C" fn(*mut AAudioStream, *mut c_void, i32);

const AAUDIO_OK: i32 = 0;
const DIRECTION_OUTPUT: i32 = 0;
const SHARING_SHARED: i32 = 1;
const FORMAT_FLOAT: i32 = 2;
const PERFORMANCE_POWER_SAVING: i32 = 11;
const USAGE_MEDIA: i32 = 1;
const CONTENT_MOVIE: i32 = 3;
const CALLBACK_CONTINUE: i32 = 0;
const CLOCK_MONOTONIC: i32 = 1;
const CHANNELS: usize = 2;
const NANOS_PER_SECOND: i64 = 1_000_000_000;

#[repr(C)]
struct Timespec {
    seconds: c_long,
    nanoseconds: c_long,
}

#[link(name = "aaudio")]
unsafe extern "C" {
    fn AAudio_createStreamBuilder(builder: *mut *mut AAudioStreamBuilder) -> i32;
    fn AAudioStreamBuilder_setDirection(builder: *mut AAudioStreamBuilder, direction: i32);
    fn AAudioStreamBuilder_setSharingMode(builder: *mut AAudioStreamBuilder, mode: i32);
    fn AAudioStreamBuilder_setSampleRate(builder: *mut AAudioStreamBuilder, rate: i32);
    fn AAudioStreamBuilder_setChannelCount(builder: *mut AAudioStreamBuilder, channels: i32);
    fn AAudioStreamBuilder_setFormat(builder: *mut AAudioStreamBuilder, format: i32);
    fn AAudioStreamBuilder_setPerformanceMode(builder: *mut AAudioStreamBuilder, mode: i32);
    fn AAudioStreamBuilder_setUsage(builder: *mut AAudioStreamBuilder, usage: i32);
    fn AAudioStreamBuilder_setContentType(builder: *mut AAudioStreamBuilder, content: i32);
    fn AAudioStreamBuilder_setDataCallback(
        builder: *mut AAudioStreamBuilder,
        callback: DataCallback,
        user: *mut c_void,
    );
    fn AAudioStreamBuilder_setErrorCallback(
        builder: *mut AAudioStreamBuilder,
        callback: ErrorCallback,
        user: *mut c_void,
    );
    fn AAudioStreamBuilder_openStream(
        builder: *mut AAudioStreamBuilder,
        stream: *mut *mut AAudioStream,
    ) -> i32;
    fn AAudioStreamBuilder_delete(builder: *mut AAudioStreamBuilder) -> i32;
    fn AAudioStream_requestStart(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_close(stream: *mut AAudioStream) -> i32;
    fn AAudioStream_getTimestamp(
        stream: *mut AAudioStream,
        clock: i32,
        position: *mut i64,
        time_ns: *mut i64,
    ) -> i32;
    fn AAudioStream_getFramesRead(stream: *mut AAudioStream) -> i64;
    fn AAudio_convertResultToText(result: i32) -> *const std::ffi::c_char;
}

unsafe extern "C" {
    fn clock_gettime(clock: i32, time: *mut Timespec) -> i32;
}

pub struct Stream {
    raw: *mut AAudioStream,
    fill: *mut Fill,
    disconnected: Arc<AtomicBool>,
    rate: i64,
}

unsafe impl Send for Stream {}

extern "C" fn on_data(
    _stream: *mut AAudioStream,
    user: *mut c_void,
    data: *mut c_void,
    frames: i32,
) -> i32 {
    let fill = unsafe { &mut *user.cast::<Fill>() };
    let samples =
        unsafe { std::slice::from_raw_parts_mut(data.cast::<f32>(), frames as usize * CHANNELS) };
    fill(samples);
    CALLBACK_CONTINUE
}

extern "C" fn on_error(_stream: *mut AAudioStream, user: *mut c_void, _error: i32) {
    let disconnected = unsafe { &*user.cast::<AtomicBool>() };
    disconnected.store(true, Ordering::Release);
}

fn describe(status: i32) -> String {
    let text = unsafe { std::ffi::CStr::from_ptr(AAudio_convertResultToText(status)) };
    format!("{} (AAudio status {status})", text.to_string_lossy())
}

fn monotonic_ns() -> i64 {
    let mut now = Timespec {
        seconds: 0,
        nanoseconds: 0,
    };
    unsafe { clock_gettime(CLOCK_MONOTONIC, &mut now) };
    now.seconds * NANOS_PER_SECOND + now.nanoseconds
}

pub fn open(rate: i32, fill: Fill) -> Result<Box<dyn AudioOut>, String> {
    let disconnected = Arc::new(AtomicBool::new(false));
    let fill = Box::into_raw(Box::new(fill));
    match open_stream(rate, fill, Arc::as_ptr(&disconnected)) {
        Ok(raw) => Ok(Box::new(Stream {
            raw,
            fill,
            disconnected,
            rate: i64::from(rate),
        })),
        Err(error) => {
            drop(unsafe { Box::from_raw(fill) });
            Err(error)
        }
    }
}

fn open_stream(
    rate: i32,
    fill: *mut Fill,
    disconnected: *const AtomicBool,
) -> Result<*mut AAudioStream, String> {
    let mut builder = std::ptr::null_mut();
    let status = unsafe { AAudio_createStreamBuilder(&mut builder) };
    if status != AAUDIO_OK {
        return Err(format!(
            "Android could not create an audio stream: {}",
            describe(status)
        ));
    }
    let mut raw = std::ptr::null_mut();
    let status = unsafe {
        AAudioStreamBuilder_setDirection(builder, DIRECTION_OUTPUT);
        AAudioStreamBuilder_setSharingMode(builder, SHARING_SHARED);
        AAudioStreamBuilder_setSampleRate(builder, rate);
        AAudioStreamBuilder_setChannelCount(builder, CHANNELS as i32);
        AAudioStreamBuilder_setFormat(builder, FORMAT_FLOAT);
        AAudioStreamBuilder_setPerformanceMode(builder, PERFORMANCE_POWER_SAVING);
        AAudioStreamBuilder_setUsage(builder, USAGE_MEDIA);
        AAudioStreamBuilder_setContentType(builder, CONTENT_MOVIE);
        AAudioStreamBuilder_setDataCallback(builder, on_data, fill.cast());
        AAudioStreamBuilder_setErrorCallback(builder, on_error, disconnected.cast_mut().cast());
        let status = AAudioStreamBuilder_openStream(builder, &mut raw);
        AAudioStreamBuilder_delete(builder);
        status
    };
    if status == AAUDIO_OK {
        Ok(raw)
    } else {
        Err(format!(
            "Android could not open the audio output: {}",
            describe(status)
        ))
    }
}

impl AudioOut for Stream {
    fn start(&mut self) -> Result<(), String> {
        let status = unsafe { AAudioStream_requestStart(self.raw) };
        if status == AAUDIO_OK {
            Ok(())
        } else {
            Err(format!(
                "Android could not start the audio output: {}",
                describe(status)
            ))
        }
    }

    fn presented_frames(&self) -> Option<i64> {
        let (mut position, mut at) = (0, 0);
        let status =
            unsafe { AAudioStream_getTimestamp(self.raw, CLOCK_MONOTONIC, &mut position, &mut at) };
        if status != AAUDIO_OK {
            return Some(unsafe { AAudioStream_getFramesRead(self.raw) });
        }
        let elapsed = (monotonic_ns() - at).max(0);
        Some(position + elapsed * self.rate / NANOS_PER_SECOND)
    }

    fn disconnected(&self) -> bool {
        self.disconnected.load(Ordering::Acquire)
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        unsafe {
            AAudioStream_close(self.raw);
            drop(Box::from_raw(self.fill));
        }
    }
}
