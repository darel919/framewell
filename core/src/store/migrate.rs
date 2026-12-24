use serde_json::Value;

use crate::model::FORMAT_VERSION;

pub fn migrate(value: Value, from: u32) -> Value {
    (from..FORMAT_VERSION).fold(value, |value, _| value)
}
