pub fn compensate_latency(samples: &[f32], channels: usize, latency_frames: usize) -> Vec<f32> {
    let shift = latency_frames
        .saturating_mul(channels.max(1))
        .min(samples.len());
    let mut aligned = samples[shift..].to_vec();
    aligned.resize(samples.len(), 0.0);
    aligned
}
