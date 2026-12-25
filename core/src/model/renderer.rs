use serde::{Deserialize, Serialize};

/// The renderer a project asks for. Stored with the project. Older projects read as Auto.
/// Auto is resolved when the project opens. A named renderer that the device cannot run is
/// an error, not a silent fallback.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Requested {
    #[default]
    Auto,
    Vulkan,
    Gles,
    Software,
}
