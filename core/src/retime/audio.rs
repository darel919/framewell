use super::SpeedCurve;
use crate::model::Us;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioMapping {
    pub source_us: Us,
    pub tempo: f32,
    pub pitch_ratio: f32,
}

pub fn audio_mapping(curve: &SpeedCurve, timeline_us: Us, preserve_pitch: bool) -> AudioMapping {
    let speed = curve.speed_at(timeline_us);
    AudioMapping {
        source_us: curve.source_at(timeline_us),
        tempo: speed,
        pitch_ratio: if preserve_pitch { 1.0 } else { speed },
    }
}
