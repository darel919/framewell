use crate::model::{Clip, ClipKind, ConformMode};
use crate::retime::is_keyed;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttributeGroup {
    Motion,
    Appearance,
    Crop,
    Color,
    Lut,
    Grain,
    Speed,
    Audio,
}

impl AttributeGroup {
    pub fn keyframe_keys(self) -> &'static [&'static str] {
        match self {
            Self::Motion => &["x", "y", "scale", "rotation"],
            Self::Appearance => &["opacity"],
            Self::Crop => &["cropLeft", "cropTop", "cropRight", "cropBottom"],
            _ => &[],
        }
    }
}

pub(super) fn supports_speed(clip: &Clip) -> bool {
    clip.kind == ClipKind::Media && clip.conform_mode == ConformMode::RealTime && !is_keyed(clip)
}

pub fn available(source: &Clip) -> Vec<AttributeGroup> {
    let mut groups = vec![
        AttributeGroup::Motion,
        AttributeGroup::Appearance,
        AttributeGroup::Crop,
        AttributeGroup::Color,
        AttributeGroup::Lut,
        AttributeGroup::Grain,
    ];
    if supports_speed(source) {
        groups.push(AttributeGroup::Speed);
    }
    groups.push(AttributeGroup::Audio);
    groups
}
