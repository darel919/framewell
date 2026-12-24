use crate::audio::dsp::power::mean_square;
use crate::audio::dsp::sanitize::clamp_sample_rate;

const ONSET_RATE_HZ: u32 = 100;
const MIN_TEMPO_BPM: f64 = 60.0;
const MAX_TEMPO_BPM: f64 = 200.0;
const ENERGY_FLOOR: f64 = 1e-10;
const TEMPO_CONFIDENCE: f64 = 0.2;

pub fn detect_beats(mono: &[f32], sample_rate: u32) -> Vec<i64> {
    let rate = clamp_sample_rate(sample_rate);
    let hop = (rate / ONSET_RATE_HZ) as usize;
    let hops_per_second = f64::from(rate) / hop as f64;
    let onset = onset_envelope(mono, hop);
    let Some(period) = tempo_period(&onset, hops_per_second) else {
        return Vec::new();
    };
    let phase = best_phase(&onset, period);
    snap_beats(&onset, period, phase)
        .into_iter()
        .map(|index| to_micros(index, hop, rate))
        .collect()
}

fn to_micros(index: usize, hop: usize, rate: u32) -> i64 {
    (index as f64 * hop as f64 * 1_000_000.0 / f64::from(rate)).round() as i64
}

fn onset_envelope(mono: &[f32], hop: usize) -> Vec<f64> {
    let mut previous = ENERGY_FLOOR.ln();
    mono.chunks(hop)
        .map(|chunk| {
            let current = (mean_square(chunk) + ENERGY_FLOOR).ln();
            let rise = (current - previous).max(0.0);
            previous = current;
            rise
        })
        .collect()
}

fn tempo_period(onset: &[f64], hops_per_second: f64) -> Option<f64> {
    let rhythm = centered(onset);
    let energy: f64 = rhythm.iter().map(|value| value * value).sum();
    let min_lag = (hops_per_second * 60.0 / MAX_TEMPO_BPM).floor().max(1.0) as usize;
    let max_lag = (hops_per_second * 60.0 / MIN_TEMPO_BPM).ceil() as usize;
    let (lag, score) = (min_lag..=max_lag)
        .filter(|&lag| lag + 1 < rhythm.len())
        .map(|lag| (lag, autocorrelation(&rhythm, lag)))
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    (score > TEMPO_CONFIDENCE * energy).then(|| refine_lag(&rhythm, lag))
}

fn centered(onset: &[f64]) -> Vec<f64> {
    let mean = onset.iter().sum::<f64>() / onset.len().max(1) as f64;
    onset.iter().map(|value| value - mean).collect()
}

fn autocorrelation(onset: &[f64], lag: usize) -> f64 {
    onset.iter().zip(&onset[lag..]).map(|(a, b)| a * b).sum()
}

fn refine_lag(onset: &[f64], lag: usize) -> f64 {
    let before = autocorrelation(onset, lag - 1);
    let at = autocorrelation(onset, lag);
    let after = autocorrelation(onset, lag + 1);
    let curvature = before - 2.0 * at + after;
    if curvature >= 0.0 {
        return lag as f64;
    }
    lag as f64 + (0.5 * (before - after) / curvature).clamp(-0.5, 0.5)
}

fn best_phase(onset: &[f64], period: f64) -> f64 {
    (0..period.ceil() as u32)
        .map(|offset| {
            let phase = f64::from(offset);
            (phase, comb_score(onset, period, phase))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0.0, |(phase, _)| phase)
}

fn comb_score(onset: &[f64], period: f64, phase: f64) -> f64 {
    beat_positions(onset.len(), period, phase)
        .map(|position| onset.get(position.round() as usize).copied().unwrap_or(0.0))
        .sum()
}

fn snap_beats(onset: &[f64], period: f64, phase: f64) -> Vec<usize> {
    let radius = ((period / 10.0).round() as usize).max(1);
    beat_positions(onset.len(), period, phase)
        .filter_map(|position| strongest_onset(onset, position.round() as usize, radius))
        .collect()
}

fn beat_positions(len: usize, period: f64, phase: f64) -> impl Iterator<Item = f64> {
    (0_u32..)
        .map(move |k| phase + f64::from(k) * period)
        .take_while(move |&position| position < len as f64)
}

fn strongest_onset(onset: &[f64], center: usize, radius: usize) -> Option<usize> {
    let start = center.saturating_sub(radius);
    let end = (center + radius + 1).min(onset.len());
    (start..end)
        .filter(|&index| onset[index] > 0.0)
        .max_by(|&a, &b| onset[a].total_cmp(&onset[b]))
}
