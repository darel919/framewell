#[cfg(target_os = "android")]
mod audio_out;
#[cfg(target_os = "android")]
mod codec;
#[cfg(target_os = "android")]
mod extractor;
#[cfg(target_os = "android")]
mod ffi;
#[cfg(target_os = "android")]
mod format;
#[cfg(target_os = "android")]
mod join;
#[cfg(target_os = "android")]
mod pcm;
#[cfg(target_os = "android")]
pub(crate) mod proxy;
#[cfg(target_os = "android")]
mod tracks;

use crate::color::hdr::Hdr;
use crate::media::decode::stream::Source;
use crate::media::source::probe::Probe;
use crate::model::Us;
use crate::render::sources::Stream;

pub type Fill = Box<dyn FnMut(&mut [f32]) + Send>;

pub trait AudioOut: Send {
    fn start(&mut self) -> Result<(), String>;
    fn presented_frames(&self) -> Option<i64>;
    fn disconnected(&self) -> bool;
}

#[cfg(target_os = "android")]
pub fn open_audio_out(rate: i32, fill: Fill) -> Result<Box<dyn AudioOut>, String> {
    audio_out::open(rate, fill)
}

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
pub fn open_video(
    file: (i32, i64, i64),
    track_index: u32,
    start_us: Us,
    hdr: Option<Hdr>,
    reversed: bool,
    input: crate::model::ColourSignal,
) -> Result<Box<dyn Stream + Send>, String> {
    let decoder = if reversed || input != crate::model::ColourSignal::default() {
        video::Decoder::open_interpreted(file, track_index as usize, start_us, hdr, input)?
    } else {
        video::Decoder::open(file, track_index as usize, start_us, hdr.is_some())?
    };
    Ok(Box::new(decoder.tone_mapped(hdr)))
}

#[cfg(target_os = "android")]
pub fn probe(
    fd: i32,
    offset: i64,
    length: i64,
    selected_video_track: Option<usize>,
) -> Result<Option<Probe>, String> {
    tracks::read_probe(fd, offset, length, selected_video_track)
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
pub fn open_audio_out(_rate: i32, _fill: Fill) -> Result<Box<dyn AudioOut>, String> {
    Err(UNAVAILABLE.to_owned())
}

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
pub fn open_video(
    _file: (i32, i64, i64),
    _track_index: u32,
    _start_us: Us,
    _hdr: Option<Hdr>,
    _reversed: bool,
    _input: crate::model::ColourSignal,
) -> Result<Box<dyn Stream + Send>, String> {
    Err(UNAVAILABLE.to_owned())
}

#[cfg(not(target_os = "android"))]
pub fn probe(
    _fd: i32,
    _offset: i64,
    _length: i64,
    _selected_video_track: Option<usize>,
) -> Result<Option<Probe>, String> {
    Err(UNAVAILABLE.to_owned())
}

#[cfg(target_os = "android")]
pub(crate) mod encode;
#[cfg(target_os = "android")]
pub(crate) mod mux;
#[cfg(any(target_os = "android", test))]
mod orientation;
#[cfg(target_os = "android")]
pub(crate) mod video;
#[cfg(target_os = "android")]
mod yuv;

#[cfg(target_os = "android")]
pub(crate) mod surface_video;
#[cfg(any(target_os = "android", test))]
mod yuv_signal;
