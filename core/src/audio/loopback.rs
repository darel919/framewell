use std::f64::consts::{PI, TAU};

pub const SAMPLE_RATE: u32 = 48_000;
pub const PREROLL_FRAMES: usize = 4_800;
pub const CAPTURE_FRAMES: usize = 60_000;
const PROBE_FRAMES: usize = 3_840;
const MAX_DELAY_FRAMES: usize = 36_000;
const COARSE_STEP: usize = 4;
const MIN_PEAK_GAP: usize = 288;
const MIN_CORRELATION: f64 = 0.40;
const MIN_PEAK_MARGIN: f64 = 0.10;
const MIN_RMS: f64 = 16.0;

pub fn probe() -> Vec<i16> {
    let duration = PROBE_FRAMES as f64 / f64::from(SAMPLE_RATE);
    (0..PROBE_FRAMES)
        .map(|frame| {
            let fraction = frame as f64 / PROBE_FRAMES as f64;
            let seconds = fraction * duration;
            let phase = TAU * seconds * (450.0 + 1_275.0 * fraction);
            let envelope = (PI * fraction).sin().powi(2);
            (9_000.0 * envelope * phase.sin()).round() as i16
        })
        .collect()
}

pub fn measure_us(
    samples: &[i16],
    cue_nanos: i64,
    timestamp_nanos: i64,
    timestamp_frame: i64,
) -> Option<i64> {
    if samples.len() != CAPTURE_FRAMES {
        return None;
    }
    let cue_frame =
        usize::try_from(cue_frame(cue_nanos, timestamp_nanos, timestamp_frame)?).ok()?;
    let last = cue_frame.checked_add(MAX_DELAY_FRAMES)?;
    let search = samples.get(cue_frame..last.checked_add(PROBE_FRAMES)?)?;
    let delay = peak_delay(search, &probe())?;
    Some(i64::try_from(delay).ok()? * 1_000_000 / i64::from(SAMPLE_RATE))
}

fn cue_frame(cue_nanos: i64, timestamp_nanos: i64, timestamp_frame: i64) -> Option<i64> {
    if timestamp_frame < 0 || cue_nanos <= 0 || timestamp_nanos <= 0 {
        return None;
    }
    let frame_delta = (i128::from(cue_nanos) - i128::from(timestamp_nanos))
        * i128::from(SAMPLE_RATE)
        / 1_000_000_000;
    i64::try_from(i128::from(timestamp_frame) + frame_delta).ok()
}

pub fn capture_offset_us(
    measured_us: i64,
    cue_nanos: i64,
    timestamp_nanos: i64,
    timestamp_frame: i64,
) -> Option<i64> {
    let frame = cue_frame(cue_nanos, timestamp_nanos, timestamp_frame)?;
    if frame.unsigned_abs() > u64::from(SAMPLE_RATE) {
        return None;
    }
    let cue_us = frame * 1_000_000 / i64::from(SAMPLE_RATE);
    measured_us.checked_add(cue_us)
}

fn peak_delay(search: &[i16], reference: &[i16]) -> Option<usize> {
    let last = search.len().checked_sub(reference.len())?;
    let candidates: Vec<_> = (0..=last)
        .step_by(COARSE_STEP)
        .filter_map(|delay| {
            Some((
                delay,
                correlation(
                    reference,
                    search.get(delay..delay + reference.len())?,
                    COARSE_STEP,
                ),
            ))
        })
        .collect();
    let (rough, _) = strongest(candidates.iter().copied())?;
    let first = rough.saturating_sub(COARSE_STEP);
    let end = last.min(rough + COARSE_STEP);
    let (delay, peak) = strongest((first..=end).filter_map(|delay| {
        Some((
            delay,
            correlation(reference, search.get(delay..delay + reference.len())?, 1),
        ))
    }))?;
    let runner_up = candidates
        .iter()
        .filter(|(at, _)| at.abs_diff(delay) > MIN_PEAK_GAP)
        .map(|(_, score)| *score)
        .fold(0.0, f64::max);
    (peak >= MIN_CORRELATION && peak - runner_up >= MIN_PEAK_MARGIN && delay < last)
        .then_some(delay)
}

fn strongest(candidates: impl Iterator<Item = (usize, f64)>) -> Option<(usize, f64)> {
    candidates.max_by(|(_, a), (_, b)| a.total_cmp(b))
}

fn correlation(reference: &[i16], input: &[i16], step: usize) -> f64 {
    let (mut x, mut y, mut xx, mut yy, mut xy) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (&a, &b) in reference.iter().zip(input).step_by(step) {
        let a = f64::from(a);
        let b = f64::from(b);
        x += a;
        y += b;
        xx += a * a;
        yy += b * b;
        xy += a * b;
    }
    let n = reference.len().div_ceil(step) as f64;
    let input_energy = yy - y * y / n;
    if input_energy < n * MIN_RMS.powi(2) {
        return 0.0;
    }
    let reference_energy = xx - x * x / n;
    ((xy - x * y / n) / (reference_energy * input_energy).sqrt()).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CUE: usize = 4_800;

    fn add_probe(samples: &mut [i16], delay: usize) {
        for (sample, chirp) in samples.iter_mut().skip(CUE + delay).zip(probe()) {
            *sample += chirp / 4;
        }
    }

    fn measure(samples: &[i16]) -> Option<i64> {
        measure_us(samples, 1_100_000_000, 2_000_000_000, 48_000)
    }

    #[test]
    fn finds_sample_delay_despite_noise_and_dc_offset() {
        let mut samples: Vec<i16> = (0..CAPTURE_FRAMES)
            .map(|frame| ((frame * 73 % 251) as i16) + 120)
            .collect();
        add_probe(&mut samples, 7_203);
        assert_eq!(measure(&samples), Some(150_062));
    }

    #[test]
    fn rejects_noise_and_ambiguous_echoes() {
        let mut samples: Vec<i16> = (0..CAPTURE_FRAMES)
            .map(|frame| (frame * 113 % 353) as i16)
            .collect();
        assert_eq!(measure(&samples), None);
        add_probe(&mut samples, 6_000);
        add_probe(&mut samples, 12_000);
        assert_eq!(measure(&samples), None);
    }
}
