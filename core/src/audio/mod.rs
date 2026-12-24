mod analysis;
mod dsp;
mod effects;

pub use analysis::{detect_beats, ducking_gain, envelope_db, integrated_lufs, waveform_peaks};
pub use dsp::soft_limit::soft_limit;
pub use effects::EffectChain;
