use super::ebml::{children, float, uint};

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
const PROJECTION: u32 = 0x7670;
const PROJECTION_TYPE: u32 = 0x7671;
const PROJECTION_POSE_YAW: u32 = 0x7673;
const PROJECTION_POSE_PITCH: u32 = 0x7674;
const PROJECTION_POSE_ROLL: u32 = 0x7675;
const RECTANGULAR: u64 = 0;
const QUARTER_TURN_DEGREES: f64 = 90.0;
const FULL_TURN_DEGREES: f64 = 360.0;
const QUARTER_TURN_TOLERANCE: f64 = 1e-6;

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
    pub display_rotation: Option<u16>,
}

pub fn parse_tracks(body: &[u8]) -> Option<Vec<Track>> {
    let tracks: Vec<Track> = children(body)?
        .into_iter()
        .filter(|(id, _)| *id == TRACK_ENTRY)
        .map(|(_, entry)| track(entry))
        .collect::<Option<_>>()?;
    let mut numbers: Vec<u64> = tracks.iter().map(|track| track.number).collect();
    numbers.sort_unstable();
    if numbers.contains(&0) || numbers.windows(2).any(|pair| pair[0] == pair[1]) {
        return None;
    }
    Some(tracks)
}

fn track(entry: &[u8]) -> Option<Track> {
    let mut track = Track::default();
    for (id, body) in children(entry)? {
        match id {
            TRACK_NUMBER => track.number = uint(body)?,
            TRACK_TYPE => track.kind = uint(body)?,
            CODEC_ID => track.codec_id = text(body),
            CODEC_PRIVATE => track.codec_private = body.to_vec(),
            VIDEO => {
                track.colour = video_colour(body)?;
                track.display_rotation = video_rotation(body);
            }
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

fn video_rotation(video: &[u8]) -> Option<u16> {
    let Some((_, body)) = children(video)?
        .into_iter()
        .find(|(id, _)| *id == PROJECTION)
    else {
        return Some(0);
    };
    projection_rotation(body)
}

fn projection_rotation(body: &[u8]) -> Option<u16> {
    let mut kind = RECTANGULAR;
    let mut yaw = 0.0;
    let mut pitch = 0.0;
    let mut roll = 0.0;
    for (id, value) in children(body)? {
        match id {
            PROJECTION_TYPE => kind = uint(value)?,
            PROJECTION_POSE_YAW => yaw = float(value)?,
            PROJECTION_POSE_PITCH => pitch = float(value)?,
            PROJECTION_POSE_ROLL => roll = float(value)?,
            _ => {}
        }
    }
    let plain = kind == RECTANGULAR && yaw == 0.0 && pitch == 0.0;
    plain.then(|| quarter_turn(-roll)).flatten()
}

fn quarter_turn(roll: f64) -> Option<u16> {
    let angle = roll.rem_euclid(FULL_TURN_DEGREES);
    if !angle.is_finite() {
        return None;
    }
    let turns = angle / QUARTER_TURN_DEGREES;
    let nearest = turns.round();
    if (turns - nearest).abs() > QUARTER_TURN_TOLERANCE {
        return None;
    }
    Some(nearest as u16 % 4 * 90)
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
