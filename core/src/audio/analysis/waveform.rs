use crate::audio::dsp::sanitize::finite_or_zero;

pub fn waveform_peaks(mono: &[f32], frames_per_peak: usize) -> Vec<f32> {
    mono.chunks(frames_per_peak.max(1))
        .map(|chunk| {
            chunk
                .iter()
                .map(|&sample| finite_or_zero(sample).abs())
                .fold(0.0, f32::max)
        })
        .collect()
}
