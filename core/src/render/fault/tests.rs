use super::schedule::verify_schedule;
use super::*;
use crate::model::Clip;
use crate::render::gles::{intended_stages, passes};

struct Inputs {
    intended: Vec<&'static str>,
    scheduled: Vec<&'static str>,
    completed: Vec<&'static str>,
}

fn graded_clip() -> Clip {
    let mut clip = Clip {
        id: "clip-a".into(),
        ..Clip::default()
    };
    clip.color.saturation = 0.5;
    clip
}

fn inputs(clip: &Clip, effects: bool, suppressed: Option<&str>) -> Inputs {
    let scheduled: Vec<&'static str> = passes(clip, effects).iter().map(|pass| pass.id).collect();
    let completed = scheduled
        .iter()
        .copied()
        .filter(|stage| Some(*stage) != suppressed)
        .collect();
    Inputs {
        intended: intended_stages(clip),
        scheduled,
        completed,
    }
}

fn frame<'a>(clip: &'a Clip, inputs: &'a Inputs, start_us: i64, end_us: i64) -> Frame<'a> {
    Frame {
        clip_id: &clip.id,
        backend: Backend::Media3,
        span: Span { start_us, end_us },
        user_disabled: false,
        intended: &inputs.intended,
        scheduled: &inputs.scheduled,
        completed: &inputs.completed,
    }
}

fn observe(
    session: &mut Session,
    clip: &Clip,
    inputs: &Inputs,
    start_us: i64,
    end_us: i64,
) -> bool {
    session
        .observe(&frame(clip, inputs, start_us, end_us))
        .is_ok()
}

fn checkpointed(session: &Session, start_us: i64, end_us: i64) -> bool {
    let mut written = false;
    let accepted = checkpoint(session, Span { start_us, end_us }, || written = true).is_ok();
    accepted && written
}

#[test]
fn an_interactive_gap_marks_the_grade_unavailable_until_a_clean_frame() {
    let clip = graded_clip();
    let mut preview = Session::new(Intent::Interactive);
    assert!(!observe(
        &mut preview,
        &clip,
        &inputs(&clip, true, Some("grade")),
        0,
        100
    ));
    assert_eq!(preview.grade_status(&clip.id), GradeStatus::Unavailable);
    assert_eq!(
        preview.ledger().substitutions()[0].severity,
        Severity::Substituted
    );
    assert!(observe(
        &mut preview,
        &clip,
        &inputs(&clip, true, None),
        100,
        200
    ));
    assert_eq!(preview.grade_status(&clip.id), GradeStatus::Current);
}

#[test]
fn effects_switched_off_at_runtime_fail_but_a_user_toggle_is_valid() {
    let clip = graded_clip();
    let runtime_off = inputs(&clip, false, None);

    let mut runtime = Session::new(Intent::Interactive);
    assert!(!observe(&mut runtime, &clip, &runtime_off, 0, 100));
    assert_eq!(runtime.grade_status(&clip.id), GradeStatus::Unavailable);

    let mut toggled = Session::new(Intent::Interactive);
    let mut user_frame = frame(&clip, &runtime_off, 0, 100);
    user_frame.user_disabled = true;
    assert!(toggled.observe(&user_frame).is_ok());
    assert_eq!(toggled.grade_status(&clip.id), GradeStatus::Current);

    let mut export = Session::new(Intent::Export);
    assert!(export.observe(&user_frame).is_err());
}

#[test]
fn a_required_draw_suppressed_after_scheduling_refuses_export_and_publishes_nothing() {
    let clip = graded_clip();
    let mut export = Session::new(Intent::Export);
    assert!(!observe(
        &mut export,
        &clip,
        &inputs(&clip, true, Some("grade")),
        0,
        100
    ));
    let mut publications = 0;
    assert!(publish(&export, || publications += 1).is_err());
    assert_eq!(publications, 0);
}

#[test]
fn injected_failures_hold_damaged_chunks_and_survive_resume() {
    let clip = graded_clip();
    let damaged = inputs(&clip, true, Some("grade"));
    let clean = inputs(&clip, true, None);
    let mut export = Session::new(Intent::Export);

    assert!(!observe(&mut export, &clip, &damaged, 0, 10));
    assert!(observe(&mut export, &clip, &clean, 10, 100));
    assert!(observe(&mut export, &clip, &clean, 100, 150));
    assert!(!observe(&mut export, &clip, &damaged, 150, 160));
    assert!(observe(&mut export, &clip, &clean, 160, 200));
    assert!(observe(&mut export, &clip, &clean, 200, 290));
    assert!(!observe(&mut export, &clip, &damaged, 290, 300));
    assert!(observe(&mut export, &clip, &clean, 300, 400));

    assert!(!checkpointed(&export, 0, 100));
    assert!(!checkpointed(&export, 100, 200));
    assert!(!checkpointed(&export, 200, 300));
    assert!(checkpointed(&export, 300, 400));

    let mut publications = 0;
    let hold = publish(&export, || publications += 1).err();
    assert_eq!(publications, 0);
    assert_eq!(hold.as_ref().map(|hold| hold.refusals.len()), Some(3));
    assert_eq!(
        hold.as_ref().map(Hold::retry_reason),
        Some(RetryReason::ExportHeld)
    );
    let reason = hold.and_then(|hold| hold.refusals.first().map(|refusal| refusal.reason));
    assert_eq!(reason, Some(Reason::NotDrawn));

    let json = serde_json::to_string(export.ledger()).expect("ledger serializes");
    let restored: Ledger = serde_json::from_str(&json).expect("ledger restores");
    let mut resumed = Session::resume(Intent::Export, restored);
    assert!(!checkpointed(&resumed, 0, 100));

    assert!(observe(&mut resumed, &clip, &clean, 0, 10));
    assert!(observe(&mut resumed, &clip, &clean, 150, 160));
    assert!(observe(&mut resumed, &clip, &clean, 290, 300));
    assert!(checkpointed(&resumed, 0, 400));
    assert!(publish(&resumed, || publications += 1).is_ok());
    assert_eq!(publications, 1);
}

#[test]
fn a_preview_fault_does_not_hold_a_clean_export() {
    let clip = graded_clip();
    let mut preview = Session::new(Intent::Interactive);
    assert!(!observe(
        &mut preview,
        &clip,
        &inputs(&clip, true, Some("grade")),
        0,
        100
    ));
    assert!(preview.ledger().refusals().next().is_none());

    let mut export = Session::new(Intent::Export);
    assert!(observe(
        &mut export,
        &clip,
        &inputs(&clip, true, None),
        0,
        100
    ));
    let mut publications = 0;
    assert!(publish(&export, || publications += 1).is_ok());
    assert_eq!(publications, 1);
}

#[test]
fn verify_schedule_names_a_saved_grade_missing_from_the_draws() {
    let clip = graded_clip();
    let suppressed = inputs(&clip, true, Some("grade"));
    let missing = verify_schedule(&frame(&clip, &suppressed, 0, 100), Intent::Export)
        .expect_err("a suppressed grade draw is missing");
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].stage, "grade");
    assert_eq!(missing[0].clip_id, "clip-a");
    assert_eq!(missing[0].backend, Backend::Media3);
    assert_eq!(
        missing[0].span,
        Span {
            start_us: 0,
            end_us: 100
        }
    );
    assert_eq!(missing[0].cause, Cause::NotDrawn);
}

#[test]
fn an_intentional_neutral_grade_skip_passes_verify_schedule() {
    let clip = Clip {
        id: "clip-a".into(),
        ..Clip::default()
    };
    let draws = inputs(&clip, true, None);
    assert!(verify_schedule(&frame(&clip, &draws, 0, 100), Intent::Export).is_ok());
}

#[test]
fn a_direct_failure_is_refused_on_export_and_unmeasured_on_diagnostics() {
    let report = Report {
        clip_id: "clip-a",
        backend: Backend::OpenGlEs,
        span: Span {
            start_us: 0,
            end_us: 40,
        },
        stage: "conversionLut",
        cause: Cause::MissingInput,
        reason: Reason::NotDrawn,
    };
    let mut export = Session::new(Intent::Export);
    export.fail(report);
    assert_eq!(export.ledger().refusals().count(), 1);

    let mut diagnostic = Session::new(Intent::Diagnostic);
    diagnostic.fail(report);
    assert_eq!(
        diagnostic.ledger().substitutions()[0].severity,
        Severity::Unmeasured
    );
    assert_eq!(diagnostic.ledger().refusals().count(), 0);
}
