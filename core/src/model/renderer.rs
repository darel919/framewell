use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Renderer {
    #[default]
    Auto,
    Vulkan,
    OpenGlEs,
    Software,
}

impl Renderer {
    pub fn is_auto(&self) -> bool {
        *self == Self::Auto
    }
}
