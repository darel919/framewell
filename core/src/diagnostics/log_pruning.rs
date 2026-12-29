use serde::{Deserialize, Serialize};
use serde_json::Value;

const LEVELS: [&str; 3] = ["INFO", "WARN", "ERROR"];
const TEXT_FIELDS: [&str; 4] = ["session", "thread", "subsystem", "message"];
const NUMBER_FIELDS: [&str; 2] = ["time", "elapsed"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LineFate {
    Retained,
    Expired,
    Malformed,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    line: String,
    cutoff_ms: i64,
}

impl Line {
    pub fn fate(&self) -> LineFate {
        match record_time(&self.line) {
            None => LineFate::Malformed,
            Some(time_ms) if time_ms >= self.cutoff_ms => LineFate::Retained,
            Some(_) => LineFate::Expired,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Repair {
    dropped: i64,
    terminated: bool,
}

impl Repair {
    pub fn publishes(&self) -> bool {
        self.dropped > 0 || !self.terminated
    }
}

fn record_time(line: &str) -> Option<i64> {
    let value: Value = serde_json::from_str(line).ok()?;
    let fields = value.as_object()?;
    let numbers_valid = NUMBER_FIELDS
        .iter()
        .all(|key| fields.get(*key).is_some_and(Value::is_i64));
    let text_valid = TEXT_FIELDS
        .iter()
        .all(|key| fields.get(*key).is_some_and(Value::is_string));
    let level_valid = fields
        .get("level")
        .and_then(Value::as_str)
        .is_some_and(|level| LEVELS.contains(&level));
    if numbers_valid && text_valid && level_valid {
        fields.get("time")?.as_i64()
    } else {
        None
    }
}
