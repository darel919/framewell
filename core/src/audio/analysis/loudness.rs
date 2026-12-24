use crate::audio::dsp::biquad::{Biquad, Coefficients};
use crate::audio::dsp::sanitize::{clamp_sample_rate, finite_or_zero};
use std::f64::consts::PI;

const CALIBRATION_OFFSET_DB: f64 = -0.691;
const ABSOLUTE_GATE_LUFS: f64 = -70.0;
const RELATIVE_GATE_LU: f64 = -10.0;
const SEGMENTS_PER_SECOND: u32 = 10;
const SEGMENTS_PER_BLOCK: usize = 4;

const PRE_SHELF_HZ: f64 = 1_681.974_450_955_533;
const PRE_SHELF_GAIN_DB: f64 = 3.999_843_853_973_347;
const PRE_SHELF_Q: f64 = 0.707_175_236_955_419_6;
const PRE_SHELF_BETA_EXPONENT: f64 = 0.499_666_774_154_541_6;
const RLB_HZ: f64 = 38.135_470_876_024_44;
const RLB_Q: f64 = 0.500_327_037_323_877_3;

pub fn integrated_lufs(stereo: &[f32], sample_rate: u32) -> f32 {
    let rate = clamp_sample_rate(sample_rate);
    let hop = (rate / SEGMENTS_PER_SECOND) as usize;
    let mut weighting = KWeighting::new(f64::from(rate));
    let segments: Vec<(f64, usize)> = stereo
        .chunks(2 * hop)
        .map(|chunk| segment_power(chunk, &mut weighting))
        .collect();
    let blocks = block_powers(&segments, hop);
    gated_lufs(&blocks).unwrap_or(ABSOLUTE_GATE_LUFS) as f32
}

fn segment_power(chunk: &[f32], weighting: &mut KWeighting) -> (f64, usize) {
    chunk
        .as_chunks::<2>()
        .0
        .iter()
        .fold((0.0, 0), |(power, frames), frame| {
            (power + weighting.power(frame), frames + 1)
        })
}

fn block_powers(segments: &[(f64, usize)], hop: usize) -> Vec<f64> {
    let full: Vec<f64> = segments
        .iter()
        .filter(|segment| segment.1 == hop)
        .map(|segment| segment.0)
        .collect();
    if full.len() < SEGMENTS_PER_BLOCK {
        return short_signal_power(segments);
    }
    let block_frames = (SEGMENTS_PER_BLOCK * hop) as f64;
    full.windows(SEGMENTS_PER_BLOCK)
        .map(|window| window.iter().sum::<f64>() / block_frames)
        .collect()
}

fn short_signal_power(segments: &[(f64, usize)]) -> Vec<f64> {
    let (power, frames) = segments
        .iter()
        .fold((0.0, 0), |(total, count), &(power, frames)| {
            (total + power, count + frames)
        });
    if frames == 0 {
        Vec::new()
    } else {
        vec![power / frames as f64]
    }
}

fn gated_lufs(blocks: &[f64]) -> Option<f64> {
    let absolute = power_for_lufs(ABSOLUTE_GATE_LUFS);
    let above_absolute: Vec<f64> = blocks
        .iter()
        .copied()
        .filter(|&power| power > absolute)
        .collect();
    if above_absolute.is_empty() {
        return None;
    }
    let relative = mean(&above_absolute) * 10f64.powf(RELATIVE_GATE_LU / 10.0);
    let kept: Vec<f64> = above_absolute
        .into_iter()
        .filter(|&power| power > relative)
        .collect();
    (!kept.is_empty()).then(|| to_lufs(mean(&kept)))
}

fn power_for_lufs(lufs: f64) -> f64 {
    10f64.powf((lufs - CALIBRATION_OFFSET_DB) / 10.0)
}

fn to_lufs(power: f64) -> f64 {
    CALIBRATION_OFFSET_DB + 10.0 * power.log10()
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

struct KWeighting {
    channels: [ChannelWeighting; 2],
}

impl KWeighting {
    fn new(sample_rate: f64) -> Self {
        let channel = || ChannelWeighting {
            shelf: Biquad::new(pre_filter(sample_rate)),
            high_pass: Biquad::new(rlb_filter(sample_rate)),
        };
        Self {
            channels: [channel(), channel()],
        }
    }

    fn power(&mut self, frame: &[f32]) -> f64 {
        self.channels
            .iter_mut()
            .zip(frame)
            .map(|(channel, &sample)| channel.apply(f64::from(finite_or_zero(sample))).powi(2))
            .sum()
    }
}

struct ChannelWeighting {
    shelf: Biquad,
    high_pass: Biquad,
}

impl ChannelWeighting {
    fn apply(&mut self, x: f64) -> f64 {
        self.high_pass.process(self.shelf.process(x))
    }
}

fn pre_filter(sample_rate: f64) -> Coefficients {
    let k = (PI * PRE_SHELF_HZ / sample_rate).tan();
    let vh = 10f64.powf(PRE_SHELF_GAIN_DB / 20.0);
    let vb = vh.powf(PRE_SHELF_BETA_EXPONENT);
    let a0 = 1.0 + k / PRE_SHELF_Q + k * k;
    Coefficients {
        b0: (vh + vb * k / PRE_SHELF_Q + k * k) / a0,
        b1: 2.0 * (k * k - vh) / a0,
        b2: (vh - vb * k / PRE_SHELF_Q + k * k) / a0,
        a1: 2.0 * (k * k - 1.0) / a0,
        a2: (1.0 - k / PRE_SHELF_Q + k * k) / a0,
    }
}

fn rlb_filter(sample_rate: f64) -> Coefficients {
    let k = (PI * RLB_HZ / sample_rate).tan();
    let a0 = 1.0 + k / RLB_Q + k * k;
    Coefficients {
        b0: 1.0,
        b1: -2.0,
        b2: 1.0,
        a1: 2.0 * (k * k - 1.0) / a0,
        a2: (1.0 - k / RLB_Q + k * k) / a0,
    }
}
