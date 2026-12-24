use framewell_core::subtitle::Cue;
use framewell_core::subtitle::placement::{
    ClipView, ImportError, Mode, Placement, PlanRequest, Target, TrackView, plan,
};

fn cue(start_us: i64, end_us: i64, text: &str) -> Cue {
    Cue {
        start_us,
        end_us,
        text: text.to_owned(),
    }
}

fn clip(id: &str, caption: bool, start_us: i64, end_us: i64) -> ClipView {
    ClipView {
        id: id.to_owned(),
        caption,
        start_us,
        end_us,
    }
}

fn track(id: &str, name: &str, locked: bool, clips: Vec<ClipView>) -> TrackView {
    TrackView {
        id: id.to_owned(),
        name: name.to_owned(),
        locked,
        clips,
    }
}

fn request(cues: Vec<Cue>, mode: Mode, tracks: Vec<TrackView>) -> PlanRequest {
    PlanRequest {
        cues,
        offset_us: 0,
        mode,
        tracks,
    }
}

fn new_target(name: &str) -> Target {
    Target {
        track_id: None,
        name: name.to_owned(),
    }
}

fn existing_target(track_id: &str, name: &str) -> Target {
    Target {
        track_id: Some(track_id.to_owned()),
        name: name.to_owned(),
    }
}

fn placement(target: usize, start_us: i64, end_us: i64, text: &str) -> Placement {
    Placement {
        target,
        start_us,
        end_us,
        text: text.to_owned(),
    }
}

#[test]
fn overlapping_cues_spill_into_additional_caption_tracks_and_touching_cues_share_one() {
    let cues = vec![
        cue(0, 2_000_000, "A"),
        cue(1_000_000, 3_000_000, "B"),
        cue(2_000_000, 4_000_000, "C"),
    ];
    let outcome = plan(request(cues, Mode::Merge, Vec::new())).expect("plan should succeed");
    assert_eq!(outcome.targets, vec![new_target("CC1"), new_target("CC2")]);
    assert_eq!(
        outcome.placements,
        vec![
            placement(0, 0, 2_000_000, "A"),
            placement(1, 1_000_000, 3_000_000, "B"),
            placement(0, 2_000_000, 4_000_000, "C"),
        ]
    );
    assert_eq!(outcome.existing_captions, 0);
    assert!(outcome.remove_clip_ids.is_empty());
}

#[test]
fn replace_clears_only_caption_clips_on_cc1_and_respects_other_clips() {
    let tracks = vec![
        track(
            "t1",
            "CC1",
            false,
            vec![
                clip("old", true, 0, 1_000_000),
                clip("title", false, 5_000_000, 6_000_000),
            ],
        ),
        track("t2", "CC2", false, vec![clip("older", true, 0, 1_000_000)]),
    ];
    let cues = vec![
        cue(0, 1_000_000, "New"),
        cue(5_000_000, 6_000_000, "Over title"),
    ];
    let outcome = plan(request(cues, Mode::Replace, tracks)).expect("plan should succeed");
    assert_eq!(outcome.existing_captions, 1);
    assert_eq!(outcome.remove_clip_ids, vec!["old".to_owned()]);
    assert_eq!(
        outcome.targets,
        vec![existing_target("t1", "CC1"), existing_target("t2", "CC2")]
    );
    assert_eq!(
        outcome.placements,
        vec![
            placement(0, 0, 1_000_000, "New"),
            placement(1, 5_000_000, 6_000_000, "Over title"),
        ]
    );
}

#[test]
fn merge_keeps_existing_captions_and_opens_the_next_free_caption_track() {
    let tracks = vec![
        track("t1", "CC1", false, vec![clip("old", true, 0, 1_000_000)]),
        track("t2", "CC2", false, vec![clip("older", true, 0, 1_000_000)]),
    ];
    let outcome = plan(request(vec![cue(0, 1_000_000, "New")], Mode::Merge, tracks))
        .expect("plan should succeed");
    assert_eq!(outcome.existing_captions, 1);
    assert!(outcome.remove_clip_ids.is_empty());
    assert_eq!(outcome.targets, vec![new_target("CC3")]);
    assert_eq!(outcome.placements, vec![placement(0, 0, 1_000_000, "New")]);
}

#[test]
fn locked_cc1_rejects_merge_and_replace_but_a_new_track_still_imports() {
    let tracks = vec![track("t1", "CC1", true, Vec::new())];
    for mode in [Mode::Merge, Mode::Replace] {
        let outcome = plan(request(vec![cue(0, 1_000_000, "Hi")], mode, tracks.clone()));
        assert_eq!(outcome, Err(ImportError::PrimaryLocked));
    }
    let outcome = plan(request(
        vec![cue(0, 1_000_000, "Hi")],
        Mode::NewTrack,
        tracks,
    ))
    .expect("plan should succeed");
    assert_eq!(outcome.targets, vec![new_target("CC2")]);
}

#[test]
fn plan_uses_the_camel_case_wire_format_the_app_reads() {
    let request: PlanRequest = serde_json::from_str(
        r#"{"cues":[{"startUs":0,"endUs":1000,"text":"Hi"}],"offsetUs":2000,"mode":"newTrack","tracks":[{"id":"t1","name":"CC1","locked":false,"clips":[{"id":"c1","caption":true,"startUs":0,"endUs":500}]}]}"#,
    )
    .expect("request should deserialize");
    let value = serde_json::to_value(plan(request).expect("plan should succeed"))
        .expect("plan should serialize");
    assert_eq!(value["existingCaptions"], 1);
    assert!(value["targets"][0]["trackId"].is_null());
    assert_eq!(value["placements"][0]["startUs"], 2_000);
    assert_eq!(value["placements"][0]["endUs"], 3_000);
}
