use crate::model::{Clip, ClipKind};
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

pub fn available(source: &Clip) -> Vec<AttributeGroup> {
    let mut groups = vec![
        AttributeGroup::Motion,
        AttributeGroup::Appearance,
        AttributeGroup::Crop,
        AttributeGroup::Color,
        AttributeGroup::Lut,
        AttributeGroup::Grain,
    ];
    if source.kind == ClipKind::Media {
        groups.push(AttributeGroup::Speed);
    }
    groups.push(AttributeGroup::Audio);
    groups
}
