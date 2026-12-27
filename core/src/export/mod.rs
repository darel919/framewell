mod audio_integrity;
mod bitstream;
pub(crate) mod checkpoint;
mod chunks;
mod colour;
mod content;
pub(crate) mod delivery;
mod digest;
mod geometry;
mod identity;
mod issue;
pub(crate) mod light;
pub(crate) mod matroska;
pub(crate) mod mp4;
mod naming;
#[cfg(target_os = "android")]
pub(crate) mod native;
mod ops;
mod originals;
mod outcome;
pub mod output_integrity;
mod plan;
mod presets;
mod progress;
pub(crate) mod queue;
mod range;
pub(crate) mod route;
pub(crate) mod segments;
mod signal;
mod sources;
mod timeline;
mod timing;

pub(crate) use presets::impact_of_master_change;

use serde_json::Value;

pub fn call(request: Value) -> Result<Value, String> {
    let request: ops::Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    ops::call(request)
}
