use super::ebml::{children, uint};

const TRACK_ENTRY: u32 = 0xAE;
const TRACK_NUMBER: u32 = 0xD7;
const TRACK_TYPE: u32 = 0x83;
const CODEC_ID: u32 = 0x86;
const CODEC_PRIVATE: u32 = 0x63A2;
const VIDEO: u32 = 0xE0;
const COLOUR: u32 = 0x55B0;
const MATRIX_COEFFICIENTS: u32 = 0x55B1;
const RANGE: u32 = 0x55B9;
const TRANSFER_CHARACTERISTICS: u32 = 0x55BA;
const PRIMARIES: u32 = 0x55BB;
const MAX_CLL: u32 = 0x55BC;
const MAX_FALL: u32 = 0x55BD;
const MASTERING_METADATA: u32 = 0x55D0;

pub const TRACK_TYPE_VIDEO: u64 = 1;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Colour {
    pub primaries: Option<u64>,
    pub transfer: Option<u64>,
    pub matrix: Option<u64>,
    pub range: Option<u64>,
    pub static_metadata: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Track {
    pub number: u64,
    pub kind: u64,
    pub codec_id: String,
    pub codec_private: Vec<u8>,
    pub colour: Option<Colour>,
}

pub fn parse_tracks(body: &[u8]) -> Option<Vec<Track>> {
    children(body)?
        .into_iter()
        .filter(|(id, _)| *id == TRACK_ENTRY)
        .map(|(_, entry)| track(entry))
        .collect()
}

fn track(entry: &[u8]) -> Option<Track> {
    let mut track = Track::default();
    for (id, body) in children(entry)? {
        match id {
            TRACK_NUMBER => track.number = uint(body)?,
            TRACK_TYPE => track.kind = uint(body)?,
            CODEC_ID => track.codec_id = text(body),
            CODEC_PRIVATE => track.codec_private = body.to_vec(),
            VIDEO => track.colour = video_colour(body)?,
            _ => {}
        }
    }
    Some(track)
}

fn text(body: &[u8]) -> String {
    String::from_utf8_lossy(body)
        .trim_end_matches('\0')
        .to_owned()
}

fn video_colour(video: &[u8]) -> Option<Option<Colour>> {
    let Some((_, body)) = children(video)?.into_iter().find(|(id, _)| *id == COLOUR) else {
        return Some(None);
    };
    colour_of(body).map(Some)
}

fn colour_of(body: &[u8]) -> Option<Colour> {
    let mut colour = Colour::default();
    for (id, value) in children(body)? {
        match id {
            MATRIX_COEFFICIENTS => colour.matrix = Some(uint(value)?),
            RANGE => colour.range = Some(uint(value)?),
            TRANSFER_CHARACTERISTICS => colour.transfer = Some(uint(value)?),
            PRIMARIES => colour.primaries = Some(uint(value)?),
            MAX_CLL | MAX_FALL | MASTERING_METADATA => colour.static_metadata = true,
            _ => {}
        }
    }
    Some(colour)
}
