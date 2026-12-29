mod clip;
mod colour;
mod command;
mod conform;
mod duplicate;
mod history;
mod insert;
mod library;
mod linked;
mod lut_kind;
mod marker;
mod matting;
mod ops;
mod overwrite;
mod placement;
mod rate;
mod renderer;
mod reverse;
mod rules;
mod sequence;
mod slide;
mod source_profile;
mod speed_keys;
mod track;
pub mod transition;
pub(crate) mod trim;
mod voiceover;
mod voiceover_history;

use std::fmt;

pub use command::{ClipMove, ClipPlacement, Command, Edge, ProjectEdit, TimelineEdit, TrimMode};
pub use history::{History, Scope, Step};
pub use ops::apply;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditError {
    NotFound { entity: &'static str, id: String },
    DuplicateId { entity: &'static str, id: String },
    TrackLocked { track_id: String },
    Overlap { track_id: String, clip_id: String },
    MediaInUse { media_id: String },
    SourceOutOfRange { clip_id: String },
    InsufficientHandles { clip_id: String },
    Invalid(&'static str),
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { entity, id } => write!(f, "{entity} '{id}' not found"),
            Self::DuplicateId { entity, id } => write!(f, "{entity} id '{id}' already exists"),
            Self::TrackLocked { track_id } => write!(f, "track '{track_id}' is locked"),
            Self::Overlap { track_id, clip_id } => {
                write!(f, "clip '{clip_id}' would overlap on track '{track_id}'")
            }
            Self::MediaInUse { media_id } => write!(f, "media '{media_id}' is used by a clip"),
            Self::SourceOutOfRange { clip_id } => {
                write!(f, "clip '{clip_id}' reads past the end of its media")
            }
            Self::InsufficientHandles { clip_id } => {
                write!(f, "clip '{clip_id}' has no source left to cover this edit")
            }
            Self::Invalid(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for EditError {}
