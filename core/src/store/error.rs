use std::fmt;
use std::io;

#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
    Json(serde_json::Error),
    Schema(serde_json::Error),
    SchemaField(String),
    TooLarge,
    Corrupt(&'static str),
    Invalid(&'static str),
    UnsupportedVersion { found: u32, supported: u32 },
    UnsupportedPolicy(String),
    NotFound,
    MissingBackup,
    ReadOnly,
    AlreadyExists,
}

impl StoreError {
    pub(super) fn is_missing_or_corrupt(&self) -> bool {
        matches!(
            self,
            Self::NotFound | Self::Json(_) | Self::TooLarge | Self::Corrupt(_)
        )
    }

    pub(super) fn is_unusable_backup(&self) -> bool {
        self.is_missing_or_corrupt()
            || matches!(
                self,
                Self::Schema(_)
                    | Self::SchemaField(_)
                    | Self::Invalid(_)
                    | Self::UnsupportedVersion { .. }
                    | Self::UnsupportedPolicy(_)
            )
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "project storage I/O failed: {error}"),
            Self::Json(error) => write!(f, "project data is malformed: {error}"),
            Self::Schema(error) => write!(f, "project data does not match the format: {error}"),
            Self::SchemaField(field) => {
                write!(f, "project data does not match the format at {field}")
            }
            Self::TooLarge => f.write_str("project file is larger than 64 MiB"),
            Self::Corrupt(reason) => write!(f, "project file is corrupt: {reason}"),
            Self::Invalid(reason) => write!(f, "project data is invalid: {reason}"),
            Self::UnsupportedVersion { found, supported } => write!(
                f,
                "project format {found} is not supported; this version requires format {supported}"
            ),
            Self::UnsupportedPolicy(reason) => {
                write!(
                    f,
                    "project requires a colour policy this version cannot apply: {reason}"
                )
            }
            Self::NotFound => f.write_str("no project found"),
            Self::MissingBackup => f.write_str("the selected backup is missing or damaged"),
            Self::ReadOnly => f.write_str("project was saved by a newer version and is read-only"),
            Self::AlreadyExists => f.write_str("a project already exists in this directory"),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Json(error) | Self::Schema(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for StoreError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}
