use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Ducking {
    pub source_track_id: String,
    pub threshold_db: f32,
    pub amount_db: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
}

impl Default for Ducking {
    fn default() -> Self {
        Self {
            source_track_id: String::new(),
            threshold_db: -30.0,
            amount_db: -12.0,
            attack_ms: 80.0,
            release_ms: 400.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AudioEffect {
    Eq {
        low_db: f32,
        mid_db: f32,
        high_db: f32,
    },
    Compressor {
        threshold_db: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup_db: f32,
    },
    Reverb {
        room: f32,
        mix: f32,
    },
    Delay {
        time_ms: f32,
        feedback: f32,
        mix: f32,
    },
    Chorus {
        rate_hz: f32,
        depth_ms: f32,
        mix: f32,
    },
    Flanger {
        rate_hz: f32,
        depth_ms: f32,
        feedback: f32,
        mix: f32,
    },
    Distortion {
        drive: f32,
        mix: f32,
    },
    Denoise {
        tonal_hz: f32,
        rumble_cutoff_hz: f32,
        #[serde(default, skip_serializing_if = "is_zero")]
        broadband: f32,
    },
    Limiter {
        ceiling_db: f32,
        release_ms: f32,
    },
    StereoWidth {
        width: f32,
    },
}

fn is_zero(value: &f32) -> bool {
    *value == 0.0
}

impl AudioEffect {
    pub fn id(&self) -> &'static str {
        match self {
            Self::Eq { .. } => "eq",
            Self::Compressor { .. } => "compressor",
            Self::Reverb { .. } => "reverb",
            Self::Delay { .. } => "delay",
            Self::Chorus { .. } => "chorus",
            Self::Flanger { .. } => "flanger",
            Self::Distortion { .. } => "distortion",
            Self::Denoise { .. } => "denoise",
            Self::Limiter { .. } => "limiter",
            Self::StereoWidth { .. } => "stereoWidth",
        }
    }
}
