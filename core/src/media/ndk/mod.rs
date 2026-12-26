#[cfg(target_os = "android")]
mod codec;
#[cfg(target_os = "android")]
mod extractor;
#[cfg(target_os = "android")]
mod ffi;
#[cfg(target_os = "android")]
mod format;
#[cfg(target_os = "android")]
mod pcm;
#[cfg(target_os = "android")]
mod tracks;

use crate::media::decode::stream::Source;
use crate::media::source::probe::Probe;

#[cfg(target_os = "android")]
pub fn open_pcm(
    fd: i32,
    offset: i64,
    length: i64,
    start_us: i64,
) -> Result<Box<dyn Source + Send>, String> {
    Ok(Box::new(pcm::PcmSource::open(
        fd, offset, length, start_us,
    )?))
}

#[cfg(target_os = "android")]
pub fn probe(fd: i32, offset: i64, length: i64) -> Result<Option<Probe>, String> {
    tracks::read_probe(fd, offset, length)
}

#[cfg(target_os = "android")]
fn check(status: i32, action: &str) -> Result<(), String> {
    if status == ffi::MEDIA_OK {
        Ok(())
    } else {
        Err(format!(
            "Android could not {action} (media status {status})"
        ))
    }
}

#[cfg(not(target_os = "android"))]
const UNAVAILABLE: &str = "Media decoding runs only on Android";

#[cfg(not(target_os = "android"))]
pub fn open_pcm(
    _fd: i32,
    _offset: i64,
    _length: i64,
    _start_us: i64,
) -> Result<Box<dyn Source + Send>, String> {
    Err(UNAVAILABLE.to_owned())
}

#[cfg(not(target_os = "android"))]
pub fn probe(_fd: i32, _offset: i64, _length: i64) -> Result<Option<Probe>, String> {
    Err(UNAVAILABLE.to_owned())
}

#[cfg(target_os = "android")]
pub(crate) mod encode;
#[cfg(target_os = "android")]
pub(crate) mod mux;
#[cfg(target_os = "android")]
pub(crate) mod video;
#[cfg(target_os = "android")]
mod yuv;
