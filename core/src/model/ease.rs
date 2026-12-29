use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq)]
pub enum EasePreset {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Hold,
}

impl EasePreset {
    pub fn handles(self) -> Option<EaseHandles> {
        let third = 1.0_f32 / 3.0;
        match self {
            Self::Linear => Some(EaseHandles {
                out_x: third,
                out_y: third,
                in_x: 1.0 - third,
                in_y: 1.0 - third,
            }),
            Self::EaseIn => Some(EaseHandles {
                out_x: 0.42,
                out_y: 0.0,
                in_x: 1.0,
                in_y: 1.0,
            }),
            Self::EaseOut => Some(EaseHandles {
                out_x: 0.0,
                out_y: 0.0,
                in_x: 0.58,
                in_y: 1.0,
            }),
            Self::EaseInOut => Some(EaseHandles {
                out_x: 0.42,
                out_y: 0.0,
                in_x: 0.58,
                in_y: 1.0,
            }),
            Self::Hold => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EaseHandles {
    pub out_x: f32,
    pub out_y: f32,
    pub in_x: f32,
    pub in_y: f32,
}
