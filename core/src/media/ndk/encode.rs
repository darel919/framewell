use super::codec::{Codec, Output};
use super::ffi::{AMediaCodecBufferInfo, BUFFER_FLAG_END_OF_STREAM};
use super::format::{Key, MediaFormat};
use super::mux::Mux;
use super::yuv::Layout;
use crate::compositor::Frame;
use crate::export::delivery::DeliveryTarget;
use crate::export::route::{SURFACE, Video};
use crate::render::gles::android::Renderer;
use crate::render::vulkan;
use std::ffi::c_void;

const CODEC_CONFIG: u32 = 2;
const TIMEOUT_US: i64 = 10_000;
const MAX_POLLS: usize = 500;
const STEP_TOLERANCE_US: i64 = 1_000;

pub struct Encoder {
    codec: Codec,
    mux: Mux,
    track: Option<usize>,
    layout: Option<Layout>,
    origin: Option<i64>,
    written: bool,
    expected_step: Option<i64>,
    last_pts: Option<i64>,
}

pub enum Surface {
    Gles(Box<Renderer>),
    Vulkan(vulkan::Window),
}

impl Surface {
    fn attach(renderer: crate::model::Renderer, native: *mut c_void) -> Result<Self, String> {
        match renderer {
            crate::model::Renderer::OpenGlEs => {
                Ok(Self::Gles(Box::new(Renderer::encoder(native)?)))
            }
            crate::model::Renderer::Vulkan => Ok(Self::Vulkan(vulkan::Window::encoder(native)?)),
            _ => Err("Encoder surface needs a GPU renderer".into()),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Signal {
    pub standard: i32,
    pub range: i32,
    pub profile: Option<i32>,
}

impl Signal {
    pub fn sdr(high_profile: bool) -> Self {
        Self {
            standard: 1,
            range: 2,
            profile: high_profile.then_some(8),
        }
    }

    pub fn of(target: &DeliveryTarget) -> Self {
        Self {
            standard: target.android_standard(),
            range: target.android_range(),
            profile: Some(target.android_profile),
        }
    }
}

pub struct Settings<'a> {
    pub mime: &'a str,
    pub bitrate: i32,
    pub size: (usize, usize),
    pub fps: f32,
    pub high_profile: bool,
    pub video: &'a Video,
}

impl Settings<'_> {
    fn format(&self, signal: Signal) -> Result<MediaFormat, String> {
        let mut format = MediaFormat::new(self.mime)?;
        format.set_i32(Key::Width, self.size.0 as i32);
        format.set_i32(Key::Height, self.size.1 as i32);
        format.set_float(c"frame-rate", self.fps);
        format.set(c"i-frame-interval", 1);
        format.set(c"max-bframes", 0);
        format.set(c"bitrate", self.bitrate);
        format.set(c"color-format", self.video.format);
        self.signal(&mut format, signal);
        if let Some(profile) = signal.profile {
            format.set_i32(Key::Profile, profile);
        }
        Ok(format)
    }

    fn signal(&self, format: &mut MediaFormat, signal: Signal) {
        format.set_i32(Key::ColorRange, signal.range);
        format.set_i32(Key::ColorTransfer, self.video.transfer);
        format.set_i32(Key::ColorStandard, signal.standard);
    }
}

impl Encoder {
    pub fn video(settings: Settings, path: &str) -> Result<(Self, Option<Surface>), String> {
        let signal = Signal::sdr(settings.high_profile);
        Self::video_with(settings, signal, path)
    }

    pub fn video_with(
        settings: Settings,
        signal: Signal,
        path: &str,
    ) -> Result<(Self, Option<Surface>), String> {
        let format = settings.format(signal)?;
        let codec = Codec::encoder(Some(&settings.video.name), &format)?;
        let mut encoder = Self::open(codec, path)?;
        let surface = settings.video.format == SURFACE;
        let attached = if surface {
            Some(Surface::attach(
                settings.video.renderer,
                encoder.codec.surface()?.cast(),
            )?)
        } else {
            None
        };
        encoder.codec.start()?;
        if !surface {
            let mut input = encoder.codec.input_format()?;
            settings.signal(&mut input, signal);
            encoder.layout = Some(Layout::read(&input, 0, settings.video.format)?);
        }
        Ok((encoder, attached))
    }

    pub fn audio(rate: i32, path: &str) -> Result<Self, String> {
        let mut format = MediaFormat::new("audio/mp4a-latm")?;
        format.set_i32(Key::SampleRate, rate);
        format.set_i32(Key::ChannelCount, 2);
        format.set(c"bitrate", 128_000);
        format.set(c"aac-profile", 2);
        let mut encoder = Self::open(Codec::encoder(None, &format)?, path)?;
        encoder.codec.start()?;
        Ok(encoder)
    }

    fn open(codec: Codec, path: &str) -> Result<Self, String> {
        let mux = Mux::create(path)?;
        Ok(Self {
            codec,
            mux,
            track: None,
            layout: None,
            origin: None,
            written: false,
            expected_step: None,
            last_pts: None,
        })
    }

    pub fn anchored(mut self, origin_us: i64) -> Self {
        self.origin = Some(origin_us);
        self
    }

    pub fn expect_frame_step(&mut self, step_us: i64) {
        self.expected_step = Some(step_us);
    }

    pub fn name(&self) -> Result<String, String> {
        self.codec.name()
    }

    pub fn picture(&mut self, frame: &Frame, pts: i64, convert: bool) -> Result<(), String> {
        let layout = self.layout.ok_or("Missing encoder input layout")?;
        self.input(pts, 0, |data| layout.encode(frame, data, convert))
    }

    pub fn samples(&mut self, pcm: &[f32], pts: i64) -> Result<(), String> {
        self.input(pts, 0, |data| {
            let bytes = data
                .get_mut(..pcm.len() * 2)
                .ok_or("Short AAC input buffer")?;
            for (sample, word) in pcm.iter().zip(bytes.chunks_exact_mut(2)) {
                let value = (sample.clamp(-1.0, 1.0) * 32767.0) as i16;
                word.copy_from_slice(&value.to_le_bytes());
            }
            Ok(bytes.len())
        })
    }

    fn input(
        &mut self,
        pts: i64,
        flags: u32,
        fill: impl FnOnce(&mut [u8]) -> Result<usize, String>,
    ) -> Result<(), String> {
        for _ in 0..MAX_POLLS {
            self.drain(false)?;
            if let Some(index) = self.codec.dequeue_input(TIMEOUT_US) {
                let size = self.codec.with_input(index, fill)??;
                return self.codec.queue_input(index, size, pts as u64, flags);
            }
        }
        Err("Encoder input stalled".into())
    }

    pub fn finish(mut self, surface: bool, end_us: i64) -> Result<(), String> {
        if surface {
            self.codec.end_surface()?;
        } else {
            self.input(end_us, BUFFER_FLAG_END_OF_STREAM, |_| Ok(0))?;
        }
        self.drain(true)?;
        if !self.written {
            return Err("No samples were encoded".into());
        }
        self.mux.finish()
    }

    pub fn drain(&mut self, finishing: bool) -> Result<(), String> {
        let mut pending = 0;
        loop {
            match self
                .codec
                .dequeue_output(if finishing { TIMEOUT_US } else { 0 })
            {
                Output::Pending if !finishing => return Ok(()),
                Output::Pending if pending >= MAX_POLLS => return Err("Encoder stalled".into()),
                Output::Pending => pending += 1,
                Output::FormatChanged => {
                    self.track = Some(self.mux.track(&self.codec.output_format()?)?);
                    self.mux.start()?;
                }
                Output::Buffer { index, info } => {
                    pending = 0;
                    let result = self.write(index, &info);
                    self.codec.release_output(index)?;
                    result?;
                    if info.flags & BUFFER_FLAG_END_OF_STREAM != 0 {
                        return Ok(());
                    }
                }
            }
        }
    }

    fn check_step(&mut self, pts: i64) -> Result<(), String> {
        if let (Some(step), Some(last)) = (self.expected_step, self.last_pts)
            && (pts - last - step).abs() > STEP_TOLERANCE_US
        {
            return Err("Encoder timestamps do not follow the frame cadence".into());
        }
        self.last_pts = Some(pts);
        Ok(())
    }

    fn write(&mut self, index: usize, info: &AMediaCodecBufferInfo) -> Result<(), String> {
        if info.size == 0 || info.flags & CODEC_CONFIG != 0 {
            return Ok(());
        }
        let track = self
            .track
            .ok_or("Encoder produced data before its format")?;
        let pts = info.presentation_time_us - *self.origin.get_or_insert(info.presentation_time_us);
        self.check_step(pts)?;
        self.written = true;
        self.codec
            .with_output(index, info.offset, info.size, |data| {
                self.mux.write(track, data, pts, info.flags)
            })?
    }
}
