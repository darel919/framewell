use super::boxes::{Atom, be32, read, tail, walk};
use super::config::{self, Colr};
use super::samples::Tables;
use super::window::Window;
use super::{Inspection, SampleDescription};
use crate::export::bitstream::{Codec, Observations, Signal};
use crate::export::light::ContentLight;
use std::ops::Range;

#[derive(Default)]
pub struct TrackEntry {
    pub id: Option<u32>,
    pub video: bool,
    pub media_info: Option<Range<u64>>,
    pub display_rotation: Option<u16>,
}

pub struct Description {
    codec: Codec,
    colour: Vec<Signal>,
    icc: bool,
    length: usize,
    observations: Observations,
    content_light: Option<ContentLight>,
}

#[derive(Default)]
pub struct VideoTrack {
    descriptions: Vec<Description>,
    tables: Tables,
}

pub fn read_tracks(window: &mut Window, movie: Range<u64>) -> Option<Vec<TrackEntry>> {
    let mut tracks = Vec::new();
    walk(window, movie, |window, atom| {
        if &atom.kind == b"trak" {
            tracks.push(track_entry(window, atom)?);
        }
        Some(())
    })?;
    Some(tracks)
}

fn track_entry(window: &mut Window, atom: Atom) -> Option<TrackEntry> {
    let mut entry = TrackEntry::default();
    walk(window, atom.payload, |window, child| {
        match &child.kind {
            b"tkhd" => {
                let header = read(window, child.payload)?;
                entry.id = track_id(&header);
                entry.display_rotation = display_rotation(&header);
            }
            b"mdia" => read_media(window, child.payload, &mut entry)?,
            _ => {}
        }
        Some(())
    })?;
    Some(entry)
}

fn read_media(window: &mut Window, range: Range<u64>, entry: &mut TrackEntry) -> Option<()> {
    walk(window, range, |window, child| {
        match &child.kind {
            b"hdlr" => entry.video = read(window, child.payload)?.get(8..12)? == b"vide",
            b"minf" => entry.media_info = Some(child.payload),
            _ => {}
        }
        Some(())
    })
}

fn track_id(header: &[u8]) -> Option<u32> {
    let offset = match *header.first()? {
        0 => 12,
        1 => 20,
        _ => return None,
    };
    be32(tail(header, offset)?)
}

const UNIT: i32 = 0x0001_0000;
const QUARTER_TURNS: [([i32; 4], u16); 4] = [
    ([UNIT, 0, 0, UNIT], 0),
    ([0, UNIT, -UNIT, 0], 90),
    ([-UNIT, 0, 0, -UNIT], 180),
    ([0, -UNIT, UNIT, 0], 270),
];

pub(super) fn display_rotation(header: &[u8]) -> Option<u16> {
    let offset = match *header.first()? {
        0 => 40,
        1 => 52,
        _ => return None,
    };
    let matrix = tail(header, offset)?;
    let fixed = |at: usize| -> Option<i32> {
        Some(i32::from_be_bytes(matrix.get(at..at + 4)?.try_into().ok()?))
    };
    let transform = [fixed(0)?, fixed(4)?, fixed(12)?, fixed(16)?];
    QUARTER_TURNS
        .iter()
        .find(|(quarter, _)| *quarter == transform)
        .map(|(_, degrees)| *degrees)
}

pub fn video_track(window: &mut Window, range: Range<u64>) -> Option<VideoTrack> {
    let mut track = VideoTrack::default();
    walk(window, range, |window, atom| {
        if &atom.kind == b"stbl" {
            walk(window, atom.payload, |window, atom| {
                if &atom.kind == b"stsd" {
                    let header_end = atom.payload.start.checked_add(8)?;
                    let header = read(window, atom.payload.start..header_end)?;
                    let count = be32(tail(&header, 4)?)?;
                    walk(window, header_end..atom.payload.end, |window, entry| {
                        track.descriptions.push(description(window, entry)?);
                        Some(())
                    })?;
                    if track.descriptions.len() != count as usize {
                        return None;
                    }
                } else {
                    track.tables.load(window, atom)?;
                }
                Some(())
            })?;
        }
        Some(())
    })?;
    Some(track)
}

fn description(window: &mut Window, entry: Atom) -> Option<Description> {
    let (codec, config_kind) = match &entry.kind {
        b"avc1" | b"avc3" => (Codec::Avc, b"avcC"),
        b"hvc1" | b"hev1" => (Codec::Hevc, b"hvcC"),
        b"av01" => (Codec::Av1, b"av1C"),
        _ => return None,
    };
    let mut colour = Vec::new();
    let mut icc = false;
    let mut observations = Observations::default();
    let mut length = None;
    let mut content_light = None;
    let start = entry.payload.start.checked_add(78)?;
    walk(window, start..entry.payload.end, |window, atom| {
        match &atom.kind {
            b"colr" => match config::colour(&read(window, atom.payload)?) {
                Some(Colr::Signal(signal)) => colour.push(signal),
                Some(Colr::Icc) => icc = true,
                None => {}
            },
            b"clli" => match (
                ContentLight::from_clli(&read(window, atom.payload)?),
                content_light,
            ) {
                (Some(light), None) => content_light = Some(light),
                _ => observations.hdr_metadata = true,
            },
            b"mdcv" | b"dvcC" | b"dvvC" => observations.hdr_metadata = true,
            kind if kind == config_kind => {
                let data = read(window, atom.payload)?;
                length = Some(config::parse(codec, &data, &mut observations)?);
            }
            _ => {}
        }
        Some(())
    })?;
    Some(Description {
        codec,
        colour,
        icc,
        length: length?,
        observations,
        content_light,
    })
}

impl Description {
    fn into_sample(self) -> SampleDescription {
        SampleDescription {
            mime: self.codec.mime().to_owned(),
            container_colour: self.colour,
            icc: self.icc,
            headers: self.observations.headers,
            hdr_metadata: self.observations.hdr_metadata,
            display_rotation: None,
            content_light: self.content_light,
        }
    }
}

impl VideoTrack {
    pub fn description(self, mime: &str) -> Option<SampleDescription> {
        let mut matching = self
            .descriptions
            .into_iter()
            .filter(|entry| entry.codec.mime() == mime);
        let description = matching.next()?;
        matching.next().is_none().then(|| description.into_sample())
    }

    pub fn inspect(self, window: &mut Window, media_data: &[Range<u64>]) -> Option<Inspection> {
        let mut descriptions = self.descriptions;
        let samples = self
            .tables
            .inspect(window, media_data, None, |index, sample| {
                let entry = descriptions.get_mut(index)?;
                config::sample(entry.codec, entry.length, sample, &mut entry.observations)
            })?;
        Some(Inspection {
            container: "mp4".to_owned(),
            tracks: descriptions
                .into_iter()
                .map(Description::into_sample)
                .collect(),
            samples,
        })
    }

    pub fn probe(
        self,
        window: &mut Window,
        media_data: &[Range<u64>],
        mime: &str,
        limit: u32,
    ) -> Option<SampleDescription> {
        let mut matching = self
            .descriptions
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.codec.mime() == mime)
            .map(|(index, _)| index);
        let index = matching.next()?;
        if matching.next().is_some() {
            return None;
        }
        let mut descriptions = self.descriptions;
        self.tables
            .inspect(window, media_data, Some(limit), |sample_index, sample| {
                if sample_index != index {
                    return Some(());
                }
                let entry = descriptions.get_mut(index)?;
                config::sample(entry.codec, entry.length, sample, &mut entry.observations)
            })?;
        descriptions
            .into_iter()
            .nth(index)
            .map(Description::into_sample)
    }
}
