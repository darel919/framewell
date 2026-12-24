use crate::audio::dsp::decibel::gain_to_db;
use crate::audio::dsp::power::mean_square;

pub fn envelope_db(mono: &[f32], sample_rate: u32, window_ms: u32) -> Vec<f32> {
    let window = window_frames(sample_rate, window_ms);
    mono.chunks(window)
        .map(|chunk| gain_to_db(mean_square(chunk).sqrt()) as f32)
        .collect()
}

fn window_frames(sample_rate: u32, window_ms: u32) -> usize {
    let frames = u64::from(sample_rate) * u64::from(window_ms) / 1_000;
    frames.clamp(1, u64::from(u32::MAX)) as usize
}
