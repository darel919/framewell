use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NewVisualClipSize {
    #[default]
    Fit,
    FillFrame,
    OriginalSize,
    BlurredBackground,
}
