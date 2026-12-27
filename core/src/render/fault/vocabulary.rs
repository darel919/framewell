use crate::model::Us;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Intent {
    Interactive,
    Diagnostic,
    Export,
}

impl Intent {
    pub fn severity(self) -> Severity {
        match self {
            Self::Interactive => Severity::Substituted,
            Self::Diagnostic => Severity::Unmeasured,
            Self::Export => Severity::Refused,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Severity {
    Substituted,
    Unmeasured,
    Refused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Backend {
    Media3,
    OpenGlEs,
    Vulkan,
    Software,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Cause {
    NotScheduled,
    NotDrawn,
    Failed,
    ShaderCompile,
    MissingInput,
    Precision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    NotScheduled,
    NotDrawn,
    Unobserved,
    MatteUnavailable,
    HeldHdrFrame,
}

impl Reason {
    pub fn code(self) -> &'static str {
        match self {
            Self::NotScheduled => "notScheduled",
            Self::NotDrawn => "notDrawn",
            Self::Unobserved => "unobserved",
            Self::MatteUnavailable => "matteUnavailable",
            Self::HeldHdrFrame => "heldHdrFrame",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Span {
    pub start_us: Us,
    pub end_us: Us,
}

impl Span {
    pub fn overlaps(self, other: Span) -> bool {
        self.start_us < other.end_us && other.start_us < self.end_us
    }

    pub fn touches(self, other: Span) -> bool {
        self.start_us <= other.end_us && other.start_us <= self.end_us
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GradeStatus {
    Current,
    Unavailable,
}
