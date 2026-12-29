use super::{MAX_CUBE_BYTES, MAX_SIZE, MIN_SIZE};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LutError {
    TooLarge { bytes: usize },
    MissingSize,
    SizeOutOfRange { size: usize },
    UnsupportedKeyword { line: usize },
    OneDimensional { line: usize },
    DegenerateDomain,
    Malformed { line: usize },
    NonFinite { line: usize },
    EntryCount { expected: usize, found: usize },
}

impl fmt::Display for LutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { bytes } => {
                write!(f, "cube file is {bytes} bytes, limit is {MAX_CUBE_BYTES}")
            }
            Self::MissingSize => write!(f, "LUT_3D_SIZE must come before the LUT data"),
            Self::SizeOutOfRange { size } => {
                write!(f, "LUT_3D_SIZE {size} is outside {MIN_SIZE}..={MAX_SIZE}")
            }
            Self::UnsupportedKeyword { line } => write!(
                f,
                "line {line}: unsupported keyword, only 3D .cube LUTs are accepted"
            ),
            Self::OneDimensional { line } => write!(
                f,
                "line {line}: 1D LUTs are not supported, export a 3D .cube table"
            ),
            Self::DegenerateDomain => {
                write!(
                    f,
                    "DOMAIN_MAX must be greater than DOMAIN_MIN on every channel"
                )
            }
            Self::Malformed { line } => write!(f, "line {line}: malformed value"),
            Self::NonFinite { line } => write!(f, "line {line}: value is not a finite number"),
            Self::EntryCount { expected, found } => {
                write!(f, "expected {expected} LUT entries, found {found}")
            }
        }
    }
}

impl std::error::Error for LutError {}
