mod beats;
mod ducking;
mod envelope;
mod loudness;
mod waveform;

pub use beats::detect_beats;
pub use ducking::ducking_gain;
pub use envelope::envelope_db;
pub use loudness::integrated_lufs;
pub use waveform::waveform_peaks;
