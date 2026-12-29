use super::frames::FrameInput;
use super::path::smooth;
use crate::base64;
use serde::Deserialize;

const MAX_TRACK_SAMPLES: usize = 512;
const MAX_TRACKS: usize = 16;
const MAX_SAMPLE_BYTES: usize = 64 * 1024;
const MAX_TRACK_BYTES: usize = 4 * 1024 * 1024;
const MAX_KEYS: usize = 16_384;
const MAX_ORIENTATIONS: usize = 50_000;
const MAX_DEPTH: usize = 8;
const MAX_INTERVAL_US: i64 = 5_000_000;
const SMOOTHING_HALF_WINDOW_US: i64 = 750_000;
const MAX_ENCODED_BYTES: usize = 6 * 1024 * 1024;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MotionTrackInput {
    pub samples: Vec<MotionPayloadInput>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MotionPayloadInput {
    pub time_us: i64,
    pub data: String,
}

#[derive(Clone, Copy)]
struct Quaternion {
    w: f32,
    x: f32,
    y: f32,
    z: f32,
}

struct Orientation {
    time_us: i64,
    roll: f32,
}

pub(super) fn roll_corrections(
    frames: &[FrameInput],
    tracks: &[MotionTrackInput],
) -> Option<Vec<f32>> {
    if tracks.len() > MAX_TRACKS
        || tracks
            .iter()
            .any(|track| track.samples.len() > MAX_TRACK_SAMPLES)
    {
        return None;
    }
    let encoded_bytes = tracks
        .iter()
        .flat_map(|track| &track.samples)
        .try_fold(0usize, |total, sample| total.checked_add(sample.data.len()))?;
    if encoded_bytes > MAX_ENCODED_BYTES {
        return None;
    }
    let mut candidates = tracks.iter().filter_map(parse_track);
    let orientations = candidates.next()?;
    if candidates.next().is_some() {
        return None;
    }
    let source_times: Vec<i64> = frames
        .iter()
        .map(|frame| frame.source_us)
        .collect::<Option<_>>()?;
    let mut rolls = source_times
        .iter()
        .map(|&time_us| roll_at(&orientations, time_us))
        .collect::<Option<Vec<_>>>()?;
    unwrap(&mut rolls);
    let times: Vec<i64> = frames.iter().map(|frame| frame.time_us).collect();
    let path: Vec<[f32; 2]> = rolls.iter().map(|&roll| [roll, 0.0]).collect();
    let smoothed = smooth(&times, &path, SMOOTHING_HALF_WINDOW_US);
    Some(
        rolls
            .iter()
            .zip(smoothed)
            .map(|(&roll, steady)| (steady[0] - roll).to_degrees())
            .collect(),
    )
}

fn parse_track(track: &MotionTrackInput) -> Option<Vec<Orientation>> {
    let samples = &track.samples;
    if samples.len() < 2
        || samples.len() > MAX_TRACK_SAMPLES
        || samples
            .windows(2)
            .any(|pair| pair[1].time_us <= pair[0].time_us)
    {
        return None;
    }
    let mut total_bytes = 0usize;
    let mut groups = Vec::with_capacity(samples.len());
    let mut key_count = 0usize;
    for sample in samples {
        if sample.data.len() > MAX_SAMPLE_BYTES.saturating_mul(4).div_ceil(3) + 4 {
            return None;
        }
        let payload = base64::decode(&sample.data).ok()?;
        total_bytes = total_bytes.checked_add(payload.len())?;
        if payload.len() > MAX_SAMPLE_BYTES || total_bytes > MAX_TRACK_BYTES {
            return None;
        }
        let orientations = parse_payload(&payload, &mut key_count)?;
        if !orientations.is_empty() {
            groups.push((sample.time_us, orientations));
        }
    }
    if groups.len() < 2 {
        return None;
    }
    let mut timed = Vec::new();
    for index in 0..groups.len() {
        let (time_us, quaternions) = groups.get(index)?;
        let duration_us = if let Some((next_us, _)) = groups.get(index + 1) {
            next_us.checked_sub(*time_us)?
        } else {
            let (previous_us, _) = groups.get(index.checked_sub(1)?)?;
            time_us.checked_sub(*previous_us)?
        };
        if duration_us <= 0 || duration_us > MAX_INTERVAL_US {
            return None;
        }
        for (sample_index, quaternion) in quaternions.iter().enumerate() {
            let offset = i64::try_from(sample_index).ok()?.checked_mul(duration_us)?
                / i64::try_from(quaternions.len()).ok()?;
            timed.push((time_us.checked_add(offset)?, *quaternion));
            if timed.len() > MAX_ORIENTATIONS {
                return None;
            }
        }
    }
    let reference = timed.first()?.1;
    let mut orientations: Vec<Orientation> = timed
        .into_iter()
        .map(|(time_us, quaternion)| Orientation {
            time_us,
            roll: relative_roll(reference, quaternion),
        })
        .collect();
    if orientations
        .windows(2)
        .any(|pair| pair[1].time_us <= pair[0].time_us)
    {
        return None;
    }
    let mut rolls: Vec<f32> = orientations.iter().map(|sample| sample.roll).collect();
    unwrap(&mut rolls);
    for (orientation, roll) in orientations.iter_mut().zip(rolls) {
        orientation.roll = roll;
    }
    Some(orientations)
}

fn parse_payload(payload: &[u8], key_count: &mut usize) -> Option<Vec<Quaternion>> {
    let mut orientations = Vec::new();
    parse_entries(payload, 0, key_count, &mut orientations)?;
    Some(orientations)
}

fn parse_entries(
    data: &[u8],
    depth: usize,
    key_count: &mut usize,
    orientations: &mut Vec<Quaternion>,
) -> Option<()> {
    if depth > MAX_DEPTH {
        return None;
    }
    let mut scale = None;
    let mut offset = 0usize;
    while offset < data.len() {
        let header = data.get(offset..offset.checked_add(8)?)?;
        *key_count = (*key_count).checked_add(1)?;
        if *key_count > MAX_KEYS {
            return None;
        }
        let key = header.get(..4)?;
        let kind = *header.get(4)?;
        let size = usize::from(*header.get(5)?);
        let count = usize::from(u16::from_be_bytes([*header.get(6)?, *header.get(7)?]));
        let value_len = size.checked_mul(count)?;
        let value_start = offset.checked_add(8)?;
        let value_end = value_start.checked_add(value_len)?;
        let value = data.get(value_start..value_end)?;
        if kind == 0 || key == b"DEVC" || key == b"STRM" {
            parse_entries(value, depth + 1, key_count, orientations)?;
        } else if key == b"SCAL" {
            scale = Some(parse_scales(kind, size, count, value));
        } else if key == b"CORI" {
            if scale.as_ref().is_some_and(Option::is_none) {
                return None;
            }
            let scales = scale.as_ref().and_then(Option::as_ref);
            orientations.extend(parse_quaternions(kind, size, count, value, scales)?);
            if orientations.len() > MAX_ORIENTATIONS {
                return None;
            }
        }
        let padded_len = value_len.checked_add(3)? & !3;
        offset = value_start.checked_add(padded_len)?;
    }
    Some(())
}

fn parse_scales(kind: u8, size: usize, count: usize, value: &[u8]) -> Option<Vec<f32>> {
    if count == 0 || count > 4 {
        return None;
    }
    let component_size = component_size(kind)?;
    if size != component_size || value.len() != size.checked_mul(count)? {
        return None;
    }
    (0..count)
        .map(|index| {
            let scale = scalar(
                kind,
                value.get(index.checked_mul(size)?..index.checked_add(1)?.checked_mul(size)?)?,
            )?;
            (scale.is_finite() && scale > 0.0).then_some(scale)
        })
        .collect()
}

fn parse_quaternions(
    kind: u8,
    size: usize,
    count: usize,
    value: &[u8],
    scales: Option<&Vec<f32>>,
) -> Option<Vec<Quaternion>> {
    let component_size = component_size(kind)?;
    if count == 0 || count > MAX_ORIENTATIONS || size != component_size.checked_mul(4)? {
        return None;
    }
    if scales.is_some_and(|scales| scales.len() != 1 && scales.len() != 4) {
        return None;
    }
    let mut result = Vec::with_capacity(count);
    for sample_index in 0..count {
        let mut values = [0.0_f32; 4];
        for (component_index, slot) in values.iter_mut().enumerate() {
            let start = sample_index
                .checked_mul(size)?
                .checked_add(component_index.checked_mul(component_size)?)?;
            let raw = scalar(kind, value.get(start..start.checked_add(component_size)?)?)?;
            let divisor = scales
                .and_then(|scales| {
                    scales.get(if scales.len() == 1 {
                        0
                    } else {
                        component_index
                    })
                })
                .copied()
                .unwrap_or_else(|| default_scale(kind));
            *slot = raw / divisor;
        }
        result.push(normalise(values)?);
    }
    Some(result)
}

fn component_size(kind: u8) -> Option<usize> {
    match kind {
        b's' | b'S' => Some(2),
        b'l' | b'L' | b'f' | b'q' => Some(4),
        _ => None,
    }
}

fn scalar(kind: u8, bytes: &[u8]) -> Option<f32> {
    Some(match kind {
        b's' => f32::from(i16::from_be_bytes(bytes.try_into().ok()?)),
        b'S' => f32::from(u16::from_be_bytes(bytes.try_into().ok()?)),
        b'l' => i32::from_be_bytes(bytes.try_into().ok()?) as f32,
        b'L' => u32::from_be_bytes(bytes.try_into().ok()?) as f32,
        b'f' => f32::from_bits(u32::from_be_bytes(bytes.try_into().ok()?)),
        b'q' => i32::from_be_bytes(bytes.try_into().ok()?) as f32 / 65_536.0,
        _ => return None,
    })
}

fn default_scale(kind: u8) -> f32 {
    match kind {
        b's' => 32_767.0,
        b'S' => 65_535.0,
        b'l' => 2_147_483_647.0,
        b'L' => 4_294_967_295.0,
        _ => 1.0,
    }
}

fn normalise(values: [f32; 4]) -> Option<Quaternion> {
    if values
        .iter()
        .any(|value| !value.is_finite() || value.abs() > 4.0)
    {
        return None;
    }
    let norm = values.iter().map(|value| value * value).sum::<f32>().sqrt();
    if !norm.is_finite() || norm < 0.1 {
        return None;
    }
    Some(Quaternion {
        w: values[0] / norm,
        x: values[1] / norm,
        y: values[2] / norm,
        z: values[3] / norm,
    })
}

fn relative_roll(reference: Quaternion, current: Quaternion) -> f32 {
    let inverse = Quaternion {
        w: reference.w,
        x: -reference.x,
        y: -reference.y,
        z: -reference.z,
    };
    let relative = multiply(inverse, current);
    (2.0 * (relative.w * relative.z + relative.x * relative.y))
        .atan2(1.0 - 2.0 * (relative.y * relative.y + relative.z * relative.z))
}

fn multiply(left: Quaternion, right: Quaternion) -> Quaternion {
    Quaternion {
        w: left.w * right.w - left.x * right.x - left.y * right.y - left.z * right.z,
        x: left.w * right.x + left.x * right.w + left.y * right.z - left.z * right.y,
        y: left.w * right.y - left.x * right.z + left.y * right.w + left.z * right.x,
        z: left.w * right.z + left.x * right.y - left.y * right.x + left.z * right.w,
    }
}

fn roll_at(orientations: &[Orientation], time_us: i64) -> Option<f32> {
    let after = orientations.partition_point(|sample| sample.time_us < time_us);
    match (
        after
            .checked_sub(1)
            .and_then(|index| orientations.get(index)),
        orientations.get(after),
    ) {
        (Some(left), Some(right)) => {
            let span = right.time_us.checked_sub(left.time_us)?;
            if span <= 0 {
                return None;
            }
            let fraction = time_us.checked_sub(left.time_us)? as f32 / span as f32;
            Some(left.roll + (right.roll - left.roll) * fraction)
        }
        (None, Some(edge)) if time_us == edge.time_us => Some(edge.roll),
        (Some(edge), None) if time_us == edge.time_us => Some(edge.roll),
        _ => None,
    }
}

fn unwrap(rolls: &mut [f32]) {
    for index in 1..rolls.len() {
        let previous = rolls[index - 1];
        while rolls[index] - previous > std::f32::consts::PI {
            rolls[index] -= std::f32::consts::TAU;
        }
        while rolls[index] - previous < -std::f32::consts::PI {
            rolls[index] += std::f32::consts::TAU;
        }
    }
}
