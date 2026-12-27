use super::*;
use crate::model::{Clip, GradeMask};
use crate::render::gles::intended_stages;
use serde_json::json;

const FRAMES: [i64; 5] = [0, 100, 200, 300, 400];

fn completed_for(clip: &Clip, draw: &str) -> Vec<&'static str> {
    match draw {
        "clipVisual" => intended_stages(clip),
        "geometryOnly" => vec![stage::GEOMETRY, stage::OPACITY, stage::FADE],
        _ => Vec::new(),
    }
}
const CHUNK: Span = Span {
    start_us: 0,
    end_us: 500,
};

fn masked_clip() -> Clip {
    let mut clip = Clip {
        id: "clip-a".into(),
        ..Clip::default()
    };
    clip.color.saturation = 0.5;
    clip.mask = Some(GradeMask::default());
    clip
}

fn request(
    clip: &Clip,
    intent: Intent,
    time_us: i64,
    draw: &str,
    failures: &[&str],
    mask_bound: bool,
) -> Media3Request {
    serde_json::from_value(json!({
        "clip": clip,
        "intent": intent,
        "effects": true,
        "timeUs": time_us,
        "draw": draw,
        "failures": failures,
        "maskBound": mask_bound,
        "completed": completed_for(clip, draw),
    }))
    .expect("media3 request parses")
}

fn clean(clip: &Clip, intent: Intent, time_us: i64) -> Media3Request {
    request(clip, intent, time_us, "clipVisual", &[], true)
}

fn truncated(clip: &Clip, intent: Intent, time_us: i64) -> Media3Request {
    request(clip, intent, time_us, "geometryOnly", &["clipVisual"], true)
}

fn export_chunk(clip: &Clip, injected: usize) -> Session {
    let mut session = Session::new(Intent::Export);
    for (index, &time_us) in FRAMES.iter().enumerate() {
        let frame = if index == injected {
            truncated(clip, Intent::Export, time_us)
        } else {
            clean(clip, Intent::Export, time_us)
        };
        record_media3(&mut session, &frame);
    }
    session
}

#[test]
fn a_media3_fault_at_the_first_mid_or_final_frame_holds_the_chunk() {
    let clip = masked_clip();
    for injected in [0, FRAMES.len() / 2, FRAMES.len() - 1] {
        let session = export_chunk(&clip, injected);
        let mut publications = 0;
        assert!(checkpoint(&session, CHUNK, || publications += 1).is_err());
        let hold = publish(&session, || publications += 1).err();
        assert_eq!(publications, 0);
        assert_eq!(
            hold.as_ref().map(Hold::retry_reason),
            Some(RetryReason::ExportHeld)
        );
        let reason = hold.and_then(|hold| hold.refusals.first().map(|refusal| refusal.reason));
        assert_eq!(reason, Some(Reason::NotDrawn));

        let faulted = media3_verdict(truncated(&clip, Intent::Export, FRAMES[injected]));
        assert!(faulted.halt.is_some());
        let clean_verdict = media3_verdict(clean(&clip, Intent::Export, FRAMES[injected]));
        assert!(clean_verdict.halt.is_none());

        let mut resumed = Session::new(Intent::Export);
        for &time_us in &FRAMES {
            record_media3(&mut resumed, &clean(&clip, Intent::Export, time_us));
        }
        assert!(checkpoint(&resumed, CHUNK, || ()).is_ok());
        assert!(publish(&resumed, || publications += 1).is_ok());
        assert_eq!(publications, 1);
    }
}

#[test]
fn a_media3_preview_fault_is_unavailable_but_does_not_hold_a_clean_export() {
    let clip = masked_clip();
    let verdict = media3_verdict(truncated(&clip, Intent::Interactive, FRAMES[2]));
    assert!(verdict.unavailable);
    assert!(verdict.halt.is_none());
    assert!(!media3_verdict(clean(&clip, Intent::Interactive, FRAMES[2])).unavailable);

    let mut export = Session::new(Intent::Export);
    for &time_us in &FRAMES {
        record_media3(&mut export, &clean(&clip, Intent::Export, time_us));
    }
    assert!(publish(&export, || ()).is_ok());
}

#[test]
fn a_clip_draw_that_reports_every_intended_stage_completes_the_schedule() {
    let clip = masked_clip();
    let verdict = media3_verdict(clean(&clip, Intent::Export, FRAMES[0]));
    assert!(verdict.halt.is_none());
    assert!(verdict.refusal.is_none());
}

#[test]
fn a_clip_draw_that_omits_the_grade_stage_fails_and_names_it() {
    let clip = masked_clip();
    let completed: Vec<&str> = intended_stages(&clip)
        .into_iter()
        .filter(|&name| name != stage::GRADE)
        .collect();
    let omitted: Media3Request = serde_json::from_value(json!({
        "clip": clip,
        "intent": Intent::Export,
        "effects": true,
        "timeUs": FRAMES[0],
        "draw": "clipVisual",
        "failures": [],
        "maskBound": true,
        "completed": completed,
    }))
    .expect("media3 request parses");
    let verdict = media3_verdict(omitted);
    assert_eq!(verdict.halt, Some(Halt::ExportHeld));
    let refusal = verdict.refusal.expect("the omitted grade stage is refused");
    assert_eq!(refusal.stage, stage::GRADE);
    assert_eq!(refusal.reason, Reason::NotDrawn);
}

#[test]
fn a_lost_mask_on_the_clip_visual_draw_is_a_gap() {
    let clip = masked_clip();
    let verdict = media3_verdict(request(
        &clip,
        Intent::Export,
        FRAMES[0],
        "clipVisual",
        &[],
        false,
    ));
    assert_eq!(verdict.halt, Some(Halt::ExportHeld));
    assert!(verdict.ledger.is_some_and(|ledger| {
        ledger
            .refusals()
            .any(|refusal| refusal.stage.contains("mask"))
    }));
}

#[test]
fn a_media3_pass_omitted_during_planning_holds_only_if_it_has_required_stages() {
    let omitted = |clip| request(clip, Intent::Export, FRAMES[0], "notScheduled", &[], false);
    let masked = masked_clip();
    let verdict = media3_verdict(omitted(&masked));
    assert_eq!(verdict.halt, Some(Halt::ExportHeld));
    assert!(verdict.ledger.is_some_and(|ledger| {
        ledger
            .refusals()
            .any(|refusal| refusal.reason == Reason::NotScheduled)
    }));
    let plain = Clip::default();
    assert!(media3_verdict(omitted(&plain)).halt.is_none());
}

fn resumed(clip: &Clip, time_us: i64, draw: &str, ledger: &Ledger) -> Media3Request {
    serde_json::from_value(json!({
        "clip": clip,
        "intent": Intent::Export,
        "effects": true,
        "timeUs": time_us,
        "draw": draw,
        "failures": [],
        "maskBound": true,
        "completed": completed_for(clip, draw),
        "ledger": ledger,
    }))
    .expect("media3 request parses")
}

#[test]
fn a_fault_in_the_job_ledger_holds_only_its_frame_until_a_clean_retry_clears_it() {
    let clip = masked_clip();
    let faulted = media3_verdict(truncated(&clip, Intent::Export, FRAMES[2]));
    assert!(faulted.halt.is_some());
    let ledger = faulted.ledger.expect("export returns the job ledger");
    assert!(
        media3_verdict(resumed(&clip, FRAMES[0], "clipVisual", &ledger))
            .halt
            .is_none()
    );
    let retried = media3_verdict(resumed(&clip, FRAMES[2], "clipVisual", &ledger));
    assert!(retried.halt.is_none());
    let cleared = retried.ledger.expect("export returns the job ledger");
    assert_eq!(cleared.refusals().count(), 0);
}

#[test]
fn a_segment_with_no_callbacks_holds_at_the_start_or_end_and_after_resume() {
    let clip = masked_clip();
    let project = json!({
        "activeSequenceId": "main",
        "media": [{"id": "m", "uri": "video.mp4", "kind": "video"}],
        "sequences": [{"id": "main", "tracks": [{"id": "v", "kind": "video", "clips": [
            {"id": "clip-a", "mediaId": "m", "startUs": 0, "durationUs": 200,
             "color": clip.color},
            {"id": "clip-b", "mediaId": "m", "startUs": 300, "durationUs": 200,
             "color": clip.color}
        ]}]}]
    });
    let mut second = clip.clone();
    second.id = "clip-b".to_owned();
    let begin = |ledger| {
        begin_obligations(
            serde_json::from_value(json!({
                "project": project, "span": CHUNK, "useProxies": false, "ledger": ledger
            }))
            .expect("obligation request"),
        )
        .expect("saved clip obligations")
    };
    for (seen, pts, missing) in [(&clip, 0, "clip-b"), (&second, 400, "clip-a")] {
        let mut chunk = Session::resume(Intent::Export, begin(Ledger::default()));
        record_media3(&mut chunk, &clean(seen, Intent::Export, pts));
        let held = finish_obligations(chunk.ledger().clone());
        let resumed = Session::resume(Intent::Export, held.clone());
        let mut writes = 0;
        let hold = checkpoint(&resumed, CHUNK, || writes += 1).expect_err("omitted clip holds");
        assert!(
            hold.refusals
                .iter()
                .any(|refusal| refusal.clip_id == missing)
        );
        assert!(publish(&resumed, || writes += 1).is_err());
        assert_eq!(writes, 0);
        let mut retried = Session::resume(Intent::Export, begin(held));
        record_media3(&mut retried, &clean(&clip, Intent::Export, 0));
        record_media3(&mut retried, &clean(&second, Intent::Export, 400));
        let complete =
            Session::resume(Intent::Export, finish_obligations(retried.ledger().clone()));
        assert!(checkpoint(&complete, CHUNK, || ()).is_ok());
    }
}
