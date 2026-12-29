mod composite;
pub(crate) mod dissolve;
pub mod effect_health;
mod effect_spans;
mod engine;
mod fallback;
mod frame_timing;
pub(crate) mod held_frame;
pub(crate) mod held_spans;
mod mix;
mod ops;
mod overlay;
mod position;
mod stall;
mod timeline;
mod tracks;
pub mod transport;

use serde_json::Value;

pub fn call(request: Value) -> Result<Value, String> {
    let request: ops::Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    ops::call(request)
}
