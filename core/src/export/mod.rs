mod audio_integrity;
mod checkpoint;
mod chunks;
mod colour;
mod digest;
mod geometry;
mod identity;
mod issue;
mod naming;
#[cfg(target_os = "android")]
pub(crate) mod native;
mod ops;
mod outcome;
pub mod output_integrity;
mod plan;
mod presets;
mod progress;
mod range;
pub(crate) mod route;
mod sources;
mod timeline;
mod timing;

use serde_json::Value;

pub fn call(request: Value) -> Result<Value, String> {
    let request: ops::Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    ops::call(request)
}
