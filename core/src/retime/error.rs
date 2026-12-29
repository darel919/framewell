use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetimeError {
    InvalidSpeed,
    InvalidHandle,
    UnorderedKeyframes,
}

impl fmt::Display for RetimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidSpeed => "speed must be a finite, positive number",
            Self::InvalidHandle => "easing handles must lie between 0 and 1",
            Self::UnorderedKeyframes => "speed keyframes must be in increasing time order",
        })
    }
}

impl std::error::Error for RetimeError {}
