#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tap {
    Source,
    Clip,
    Program,
    Simulation,
}

impl Tap {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "source" => Self::Source,
            "clip" => Self::Clip,
            "program" => Self::Program,
            "simulation" => Self::Simulation,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Clip => "clip",
            Self::Program => "program",
            Self::Simulation => "simulation",
        }
    }

    pub fn is_clip_scoped(self) -> bool {
        matches!(self, Self::Source | Self::Clip)
    }
}
