use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{MAX_CUES, SubtitleError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cue {
    pub start_us: i64,
    pub end_us: i64,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    MissingTiming,
    BadTimestamp,
    EndNotAfterStart,
    EmptyText,
    BadEvent,
    UnsupportedTiming,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Malformed {
    pub index: usize,
    pub reason: Reason,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub malformed: Vec<Malformed>,
    pub unsupported_styles: BTreeSet<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Parsed {
    pub cues: Vec<Cue>,
    pub report: Report,
}

#[derive(Default)]
pub struct Collector {
    cues: Vec<Cue>,
    report: Report,
}

impl Collector {
    pub fn cue(
        &mut self,
        index: usize,
        start_us: i64,
        end_us: i64,
        text: String,
    ) -> Result<(), SubtitleError> {
        if end_us <= start_us {
            self.reject(index, Reason::EndNotAfterStart);
        } else if text.is_empty() {
            self.reject(index, Reason::EmptyText);
        } else if self.cues.len() >= MAX_CUES {
            return Err(SubtitleError::TooManyCues { limit: MAX_CUES });
        } else {
            self.cues.push(Cue {
                start_us,
                end_us,
                text,
            });
        }
        Ok(())
    }

    pub fn reject(&mut self, index: usize, reason: Reason) {
        self.report.malformed.push(Malformed { index, reason });
    }

    pub fn unsupported(&mut self, style: impl Into<String>) {
        self.report.unsupported_styles.insert(style.into());
    }

    pub fn finish(self) -> Parsed {
        Parsed {
            cues: self.cues,
            report: self.report,
        }
    }
}
