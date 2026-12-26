use super::signal::{Depth, Signal};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timeline {
    Sdr,
    Hdr(Signal),
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subject {
    MissingClip,
    OutOfRange,
    MissingMedia,
    NoPicture,
    Graphic,
    Picture(Option<Signal>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Simulation,
    Program(Timeline),
    Clip(Subject),
    Source(Subject),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    NoAccurateTap,
    HdrProgram,
    MixedProgram,
    MissingClip,
    OutOfRange,
    MissingMedia,
    NoPicture,
    HdrClipGrade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Analysis {
    pub signal: Signal,
    pub depth: Depth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Analyze(Analysis),
    Unavailable(Reason),
}

impl Reason {
    pub fn name(self) -> &'static str {
        match self {
            Self::NoAccurateTap => "noAccurateTap",
            Self::HdrProgram => "hdrProgram",
            Self::MixedProgram => "mixedProgram",
            Self::MissingClip => "missingClip",
            Self::OutOfRange => "outOfRange",
            Self::MissingMedia => "missingMedia",
            Self::NoPicture => "noPicture",
            Self::HdrClipGrade => "hdrClipGrade",
        }
    }
}

pub fn decide(target: Target) -> Route {
    match target {
        Target::Simulation => Route::Unavailable(Reason::NoAccurateTap),
        Target::Program(Timeline::Sdr) => sdr(),
        Target::Program(Timeline::Hdr(_)) => Route::Unavailable(Reason::HdrProgram),
        Target::Program(Timeline::Mixed) => Route::Unavailable(Reason::MixedProgram),
        Target::Clip(Subject::Picture(Some(_))) => Route::Unavailable(Reason::HdrClipGrade),
        Target::Clip(subject) => clip(subject),
        Target::Source(Subject::Picture(Some(Signal::Sdr))) => sdr(),
        Target::Source(Subject::Picture(Some(signal))) => Route::Analyze(Analysis {
            signal,
            depth: Depth::Ten,
        }),
        Target::Source(subject) => source(subject),
    }
}

fn clip(subject: Subject) -> Route {
    match subject {
        Subject::Graphic | Subject::Picture(None) => sdr(),
        other => Route::Unavailable(missing_reason(other)),
    }
}

fn source(subject: Subject) -> Route {
    match subject {
        Subject::Picture(None) => sdr(),
        other => Route::Unavailable(missing_reason(other)),
    }
}

fn missing_reason(subject: Subject) -> Reason {
    match subject {
        Subject::MissingClip => Reason::MissingClip,
        Subject::OutOfRange => Reason::OutOfRange,
        Subject::MissingMedia => Reason::MissingMedia,
        Subject::NoPicture | Subject::Graphic | Subject::Picture(_) => Reason::NoPicture,
    }
}

fn sdr() -> Route {
    Route::Analyze(Analysis {
        signal: Signal::Sdr,
        depth: Depth::Eight,
    })
}
