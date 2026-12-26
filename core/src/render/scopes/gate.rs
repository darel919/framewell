#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Current,
    Late,
}

impl Verdict {
    pub fn name(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Late => "late",
        }
    }
}

pub fn judge(latest: &str, response: &str) -> Verdict {
    if latest == response {
        Verdict::Current
    } else {
        Verdict::Late
    }
}
