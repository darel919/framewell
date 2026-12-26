use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LutKind {
    #[default]
    Look,
    Conversion,
}

impl LutKind {
    pub fn is_look(&self) -> bool {
        matches!(self, Self::Look)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LutColourSpace {
    #[default]
    Rec709,
    Hlg,
    Pq,
}

impl LutColourSpace {
    pub fn is_rec709(&self) -> bool {
        matches!(self, Self::Rec709)
    }
}
