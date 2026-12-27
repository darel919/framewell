use super::signal::{Depth, Signal};
use super::tap::Tap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timeline {
    Sdr,
    Hdr(Signal),
    Mixed,
    Unresolved,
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
    Simulation(Timeline),
    Program(Timeline),
    Clip(Subject, Timeline),
    Source(Subject),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    NoAccurateTap,
    MixedProgram,
    UnresolvedMaster,
    MissingClip,
    OutOfRange,
    MissingMedia,
    NoPicture,
    HeldValue,
    PreviewDegraded,
    RendererReadbackUnavailable,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Warning {
    InputExcursion,
    OutputClipping,
    MappedHighlight,
}

impl Warning {
    pub fn name(self) -> &'static str {
        match self {
            Self::InputExcursion => "inputExcursion",
            Self::OutputClipping => "outputClipping",
            Self::MappedHighlight => "mappedHighlight",
        }
    }
}

pub fn warnings(tap: Tap) -> &'static [Warning] {
    match tap {
        Tap::Source => &[Warning::InputExcursion],
        Tap::Clip | Tap::Program => &[Warning::OutputClipping],
        Tap::Simulation => &[Warning::OutputClipping, Warning::MappedHighlight],
    }
}

impl Reason {
    pub fn name(self) -> &'static str {
        match self {
            Self::NoAccurateTap => "noAccurateTap",
            Self::MixedProgram => "mixedProgram",
            Self::UnresolvedMaster => "unresolvedMaster",
            Self::MissingClip => "missingClip",
            Self::OutOfRange => "outOfRange",
            Self::MissingMedia => "missingMedia",
            Self::NoPicture => "noPicture",
            Self::HeldValue => "heldValue",
            Self::PreviewDegraded => "previewDegraded",
            Self::RendererReadbackUnavailable => "rendererReadbackUnavailable",
        }
    }
}

pub fn guard_degraded_preview(route: Route, tap: Tap, degraded: bool) -> Route {
    if !degraded || tap == Tap::Source || matches!(route, Route::Unavailable(_)) {
        return route;
    }
    Route::Unavailable(Reason::PreviewDegraded)
}

pub fn decide(target: Target) -> Route {
    match target {
        Target::Simulation(timeline) => simulation(timeline),
        Target::Program(Timeline::Sdr) => sdr(),
        Target::Program(Timeline::Hdr(signal)) => Route::Analyze(Analysis {
            signal,
            depth: Depth::Ten,
        }),
        Target::Program(Timeline::Mixed) => Route::Unavailable(Reason::MixedProgram),
        Target::Program(Timeline::Unresolved) => Route::Unavailable(Reason::UnresolvedMaster),
        Target::Clip(subject, timeline) => clip(subject, timeline),
        Target::Source(Subject::Picture(Some(Signal::Sdr))) => sdr(),
        Target::Source(Subject::Picture(Some(signal))) => Route::Analyze(Analysis {
            signal,
            depth: Depth::Ten,
        }),
        Target::Source(subject) => source(subject),
    }
}

fn simulation(timeline: Timeline) -> Route {
    match timeline {
        Timeline::Sdr | Timeline::Hdr(_) => sdr(),
        Timeline::Mixed => Route::Unavailable(Reason::MixedProgram),
        Timeline::Unresolved => Route::Unavailable(Reason::UnresolvedMaster),
    }
}

fn clip(subject: Subject, timeline: Timeline) -> Route {
    match subject {
        Subject::Graphic | Subject::Picture(_) => signal(timeline),
        other => Route::Unavailable(missing_reason(other)),
    }
}

fn signal(timeline: Timeline) -> Route {
    match timeline {
        Timeline::Sdr => sdr(),
        Timeline::Hdr(signal) => Route::Analyze(Analysis {
            signal,
            depth: Depth::Ten,
        }),
        Timeline::Mixed => Route::Unavailable(Reason::MixedProgram),
        Timeline::Unresolved => Route::Unavailable(Reason::UnresolvedMaster),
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
