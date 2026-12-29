use std::fmt;

use super::{Format, MAX_BYTES};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubtitleError {
    TooLarge {
        bytes: usize,
    },
    Undecodable(&'static str),
    TooManyCues {
        limit: usize,
    },
    InvalidDocument {
        format: Format,
        reason: &'static str,
    },
}

impl fmt::Display for SubtitleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { bytes } => {
                write!(f, "subtitle file is {bytes} bytes, limit is {MAX_BYTES}")
            }
            Self::Undecodable(reason) => write!(f, "subtitle text could not be decoded: {reason}"),
            Self::TooManyCues { limit } => write!(f, "subtitle file has more than {limit} cues"),
            Self::InvalidDocument { format, reason } => {
                write!(f, "{format:?} document is invalid: {reason}")
            }
        }
    }
}

impl std::error::Error for SubtitleError {}
