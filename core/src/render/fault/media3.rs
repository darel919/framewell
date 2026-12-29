use super::gate::checkpoint;
use super::ledger::{Ledger, Substitution};
use super::session::{Frame, Session};
use super::stage::{APPLE_LOG2, CONVERSION_LUT, GEOMETRY, LUT, MASK};
use super::vocabulary::{Backend, GradeStatus, Intent, Span};
use crate::model::{Clip, Us};
use crate::render::gles::{intended_stages, passes};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Draw {
    NotScheduled,
    ClipVisual,
    GeometryOnly,
    Passthrough,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Failure {
    Program,
    ClipVisual,
    GeometryOnly,
    ConversionLut,
    AppleLog2,
    Lut,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Media3Request {
    clip: Box<Clip>,
    intent: Intent,
    effects: bool,
    time_us: Us,
    draw: Draw,
    failures: Vec<Failure>,
    mask_bound: bool,
    #[serde(default)]
    completed: Vec<String>,
    #[serde(default)]
    ledger: Option<Ledger>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Halt {
    ExportHeld,
    DiagnosticFault,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Media3Verdict {
    pub unavailable: bool,
    pub halt: Option<Halt>,
    pub refusal: Option<Substitution>,
    pub ledger: Option<Ledger>,
}

pub fn record_media3(session: &mut Session, request: &Media3Request) {
    let intended = intended_stages(&request.clip);
    let scheduled = scheduled(request);
    let completed = completed(request, &scheduled);
    let frame = Frame {
        clip_id: &request.clip.id,
        backend: Backend::Media3,
        span: frame_span(request.time_us),
        user_disabled: !request.effects,
        intended: &intended,
        scheduled: &scheduled,
        completed: &completed,
    };
    session.observe(&frame).ok();
}

fn frame_span(time_us: Us) -> Span {
    Span {
        start_us: time_us,
        end_us: time_us.saturating_add(1),
    }
}

pub fn media3_verdict(mut request: Media3Request) -> Media3Verdict {
    let exporting = request.intent == Intent::Export;
    let ledger = request.ledger.take().unwrap_or_default();
    let mut session = Session::resume(request.intent, ledger);
    record_media3(&mut session, &request);
    let span = frame_span(request.time_us);
    Media3Verdict {
        unavailable: session.grade_status(&request.clip.id) == GradeStatus::Unavailable,
        halt: halt(&session, span),
        refusal: exporting.then(|| first_refusal(&session, span)).flatten(),
        ledger: exporting.then(|| session.ledger().clone()),
    }
}

fn halt(session: &Session, span: Span) -> Option<Halt> {
    match session.intent() {
        Intent::Interactive => None,
        Intent::Diagnostic => session
            .ledger()
            .first_error()
            .map(|_| Halt::DiagnosticFault),
        Intent::Export => checkpoint(session, span, || ())
            .err()
            .map(|_| Halt::ExportHeld),
    }
}

fn first_refusal(session: &Session, span: Span) -> Option<Substitution> {
    checkpoint(session, span, || ())
        .err()?
        .refusals
        .into_iter()
        .next()
}

fn scheduled(request: &Media3Request) -> Vec<&'static str> {
    if request.draw == Draw::NotScheduled || request.failures.contains(&Failure::Program) {
        return Vec::new();
    }
    passes(&request.clip, request.effects)
        .iter()
        .map(|pass| pass.id)
        .collect()
}

fn completed(request: &Media3Request, scheduled: &[&'static str]) -> Vec<&'static str> {
    scheduled
        .iter()
        .copied()
        .filter(|&stage| covered(request, stage))
        .filter(|&stage| request.mask_bound || stage != MASK)
        .filter(|&stage| {
            !request
                .failures
                .iter()
                .any(|&failure| failed(failure, stage))
        })
        .collect()
}

fn covered(request: &Media3Request, stage: &str) -> bool {
    match request.draw {
        Draw::ClipVisual | Draw::GeometryOnly => {
            request.completed.iter().any(|completed| completed == stage)
        }
        Draw::Passthrough | Draw::NotScheduled => false,
    }
}

fn failed(failure: Failure, stage: &str) -> bool {
    match failure {
        Failure::Program | Failure::ClipVisual => stage != GEOMETRY,
        Failure::GeometryOnly => stage == GEOMETRY,
        Failure::ConversionLut => stage == CONVERSION_LUT,
        Failure::AppleLog2 => stage == APPLE_LOG2,
        Failure::Lut => stage == LUT,
    }
}
