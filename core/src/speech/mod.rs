mod call;
pub mod decode;
pub mod mel;
pub mod model;
pub mod run;
pub mod segment;
pub mod tokens;
pub mod vocab;
pub mod windows;

use crate::registry::Registry;
use run::Run;
use serde_json::Value;

static RUNS: Registry<Run> = Registry::new();

pub fn call(request: Value) -> Result<Value, String> {
    call::dispatch(request)
}
