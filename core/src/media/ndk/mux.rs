use super::check;
use super::extractor::Extractor;
use super::ffi::*;
use super::format::{Key, MediaFormat};
use crate::export::checkpoint::publish_gate;
use crate::export::colour::{FieldValue, Finding, Source};
use crate::export::delivery::DeliveryTarget;
use crate::export::light::{Luminance, for_transfer};
use crate::export::mp4::content_light;
use crate::export::segments::{SegmentFormat, cross_segment_issue, final_format_issue};
use serde::Deserialize;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::path::Path;

pub struct Mux {
    raw: *mut AMediaMuxer,
    started: bool,
    _file: File,
}

impl Mux {
    pub fn create(path: &str) -> Result<Self, String> {
        let file = File::options()
            .create(true)
            .truncate(true)
            .read(true)
            .write(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        let raw = unsafe { AMediaMuxer_new(file.as_raw_fd(), 0) };
        if raw.is_null() {
            return Err("Cannot create the MP4 muxer".into());
        }
        Ok(Self {
            raw,
            started: false,
            _file: file,
        })
    }

    pub fn track(&self, format: &MediaFormat) -> Result<usize, String> {
        usize::try_from(unsafe { AMediaMuxer_addTrack(self.raw, format.as_ptr()) })
            .map_err(|_| "Cannot add the encoded track".into())
    }

    pub fn start(&mut self) -> Result<(), String> {
        check(
            unsafe { AMediaMuxer_start(self.raw) },
            "start the MP4 muxer",
        )?;
        self.started = true;
        Ok(())
    }

    pub fn write(&self, track: usize, bytes: &[u8], pts: i64, flags: u32) -> Result<(), String> {
        let info = AMediaCodecBufferInfo {
            offset: 0,
            size: i32::try_from(bytes.len()).map_err(|e| e.to_string())?,
            presentation_time_us: pts,
            flags: flags & 1,
        };
        let status = unsafe { AMediaMuxer_writeSampleData(self.raw, track, bytes.as_ptr(), &info) };
        check(status, "write the MP4 sample")
    }

    pub fn finish(&mut self) -> Result<(), String> {
        if !self.started {
            return Err("Encoder returned no track".into());
        }
        self.started = false;
        check(unsafe { AMediaMuxer_stop(self.raw) }, "finish the MP4 file")
    }
}

impl Drop for Mux {
    fn drop(&mut self) {
        unsafe {
            if self.started {
                AMediaMuxer_stop(self.raw);
            }
            AMediaMuxer_delete(self.raw);
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    path: String,
    offset_us: i64,
    #[serde(default)]
    luminance: Option<Luminance>,
}

#[derive(Deserialize)]
pub struct Assembly {
    video: Vec<Segment>,
    audio: Option<Segment>,
    output: String,
    manifest: String,
    target: Option<DeliveryTarget>,
}

fn segment_format(format: &MediaFormat) -> SegmentFormat {
    SegmentFormat {
        width: format.get_i32(Key::Width),
        height: format.get_i32(Key::Height),
        standard: format.get_i32(Key::ColorStandard),
        transfer: format.get_i32(Key::ColorTransfer),
        range: format.get_i32(Key::ColorRange),
        profile: format.get_i32(Key::Profile),
        config: [c"csd-0", c"csd-1", c"csd-2"]
            .into_iter()
            .map(|key| format.config(key))
            .collect(),
    }
}

fn discard_manifest(manifest: &str) -> Result<(), String> {
    std::fs::remove_file(manifest).map_err(|e| e.to_string())
}

struct Reader {
    extractor: Extractor,
    format: MediaFormat,
    shift: i64,
    buffer: Vec<u8>,
}

impl Reader {
    fn open(segment: Segment, prefix: &str) -> Result<Self, String> {
        let file = File::open(segment.path).map_err(|e| e.to_string())?;
        let length = file.metadata().map_err(|e| e.to_string())?.len();
        let extractor = Extractor::open(file.as_raw_fd(), 0, length as i64)?;
        let format = extractor.select(prefix)?;
        let origin = extractor.sample_time();
        if origin < 0 {
            return Err(format!("Empty {prefix} track in export"));
        }
        Ok(Self {
            extractor,
            format,
            shift: segment.offset_us - origin,
            buffer: Vec::new(),
        })
    }

    fn time(&self) -> Option<i64> {
        let time = self.extractor.sample_time();
        (time >= 0).then_some(self.shift + time)
    }

    fn copy(&mut self, mux: &Mux, track: usize, time: i64) -> Result<(), String> {
        let size = self.extractor.sample_size()?;
        self.buffer.resize(size, 0);
        if self.extractor.read_sample(&mut self.buffer) != size as isize {
            return Err(format!("Cannot read encoded sample at {time} us"));
        }
        mux.write(track, &self.buffer, time, self.extractor.sample_flags())?;
        self.extractor.advance();
        Ok(())
    }
}

fn describe(finding: &Finding) -> String {
    let value = |field: &FieldValue| match field {
        FieldValue::Code(code) => (*code).to_owned(),
        FieldValue::Number(number) => number.to_string(),
        FieldValue::Text(text) => text.clone(),
    };
    let source = match finding.source {
        Source::Segment(number) => format!("segment {number}"),
        _ => "Android media format".to_owned(),
    };
    format!(
        "Export held: {} should be {}, but {} reports {}.",
        finding.field,
        value(&finding.expected),
        source,
        value(&finding.observed),
    )
}

pub fn assemble(request: Assembly) -> Result<(), String> {
    let stored = std::fs::read_to_string(&request.manifest).map_err(|e| e.to_string())?;
    publish_gate(&stored)?;
    let light = for_transfer(
        request.target.as_ref().map(DeliveryTarget::colour_transfer),
        request.video.iter().map(|part| part.luminance),
    );
    let mut mux = Mux::create(&request.output)?;
    let mut parts = request.video.into_iter();
    let mut video = Reader::open(parts.next().ok_or("Missing video parts")?, "video/")?;
    let first = segment_format(&video.format);
    if let Some(finding) = request
        .target
        .as_ref()
        .and_then(|target| final_format_issue(&first, target))
    {
        discard_manifest(&request.manifest)?;
        return Err(describe(&finding));
    }
    let picture = mux.track(&video.format)?;
    let mut audio = request
        .audio
        .map(|part| Reader::open(part, "audio/"))
        .transpose()?;
    let sound = audio.as_ref().map(|a| mux.track(&a.format)).transpose()?;
    mux.start()?;
    let mut segment = 1;
    loop {
        while let Some(pts) = video.time() {
            if let (Some(reader), Some(track)) = (&mut audio, sound) {
                reader.copy_until(&mux, track, pts)?;
            }
            video.copy(&mux, picture, pts)?;
        }
        let Some(part) = parts.next() else { break };
        segment += 1;
        let next = Reader::open(part, "video/")?;
        if let Some(finding) = cross_segment_issue(&first, &segment_format(&next.format), segment) {
            discard_manifest(&request.manifest)?;
            return Err(describe(&finding));
        }
        video = next;
    }
    if let (Some(reader), Some(track)) = (&mut audio, sound) {
        reader.copy_until(&mux, track, i64::MAX)?;
    }
    mux.finish()?;
    if let Some(light) = light {
        content_light::write(Path::new(&request.output), light)?;
    }
    Ok(())
}

impl Reader {
    fn copy_until(&mut self, mux: &Mux, track: usize, end: i64) -> Result<(), String> {
        while let Some(pts) = self.time().filter(|&pts| pts <= end) {
            self.copy(mux, track, pts)?;
        }
        Ok(())
    }
}
