mod audio_integrity;
pub(crate) mod batch;
mod bitstream;
pub(crate) mod checkpoint;
mod chunks;
mod colour;
pub(crate) mod content;
pub(crate) mod delivery;
pub(crate) mod digest;
mod frame_evidence;
pub(crate) mod geometry;
mod identity;
pub mod image_plan;
pub mod image_png;
pub(crate) mod image_sequence;
mod issue;
pub(crate) mod light;
mod lossy;
pub(crate) mod matroska;
pub(crate) mod mp4;
mod naming;
#[cfg(target_os = "android")]
pub(crate) mod native;
mod ops;
mod originals;
mod outcome;
mod output_evidence;
pub mod output_integrity;
mod plan;
mod presets;
mod progress;
pub(crate) mod queue;
pub(crate) mod range;
pub(crate) mod route;
pub(crate) mod segments;
mod signal;
mod sources;
pub(crate) mod stems;
mod timeline;
pub(crate) mod timing;

pub(crate) use presets::impact_of_master_change;

use serde_json::Value;

pub fn call(request: Value) -> Result<Value, String> {
    let request: ops::Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    ops::call(request)
}
