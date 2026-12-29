use framewell_core::export::call as export_call;
use framewell_core::playback::call as playback_call;
use serde_json::{Value, json};

fn export(request: Value) -> Value {
    export_call(request).expect("export request succeeds")
}

fn playback(request: Value) -> Value {
    playback_call(request).expect("playback request succeeds")
}

fn admission(
    preset_available: bool,
    duration_us: i64,
    has_audio: bool,
    audio_only: bool,
    end_us: i64,
) -> Value {
    export(json!({
        "op": "admission",
        "presetAvailable": preset_available,
        "timeline": { "durationUs": duration_us, "hasAudio": has_audio },
        "audioOnly": audio_only,
        "range": { "startUs": 0, "endUs": end_us },
        "target": {
            "container": "mp4", "mime": "video/avc", "primaries": 1, "transfer": 1,
            "matrix": 1, "fullRange": false, "depth": 8, "subsampling": 1, "profile": 100,
            "androidProfile": 8, "requireContainerColour": true, "metadataPolicy": "omitUnverified",
            "peakNits": 100, "intent": "finalExport",
        },
    }))
}

#[test]
fn export_identity_keeps_the_key_layout_of_existing_workspaces() {
    let identity = export(json!({
        "op": "exportIdentity",
        "snapshotSha256": "abc",
        "preset": {
            "id": "h264-1080p-30",
            "videoMime": "video/avc",
            "videoBitrate": 12000000,
            "frameRate": { "num": 30, "den": 1 },
            "hdr": false,
            "shortEdge": 1080,
            "delivery": null,
        },
        "audioOnly": false,
        "startUs": 0,
        "endUs": null,
    }));
    assert_eq!(
        identity,
        json!(
            "abc|h264-1080p-30,video/avc,12000000,Rate(num=30, den=1),false,1080,null|false|0|end"
        )
    );
}

#[test]
fn admission_reports_the_first_blocking_problem() {
    assert_eq!(
        admission(true, 10_000_000, true, false, 10_000_000),
        Value::Null
    );
    assert_eq!(
        admission(false, 0, false, true, 0),
        json!("presetUnavailable")
    );
    assert_eq!(admission(true, 0, true, false, 0), json!("timelineEmpty"));
    assert_eq!(
        admission(true, 10_000_000, true, false, 10_000_001),
        json!("rangeInvalid")
    );
    assert_eq!(
        admission(true, 10_000_000, false, true, 10_000_000),
        json!("noAudio")
    );
}

#[test]
fn gallery_name_replaces_unsafe_characters_and_falls_back_when_blank() {
    assert_eq!(
        export(json!({ "op": "galleryFileName", "projectName": "a/b:c*?\"<>|" })),
        json!("a_b_c______.mp4")
    );
    assert_eq!(
        export(json!({ "op": "galleryFileName", "projectName": "   " })),
        json!("Framewell export.mp4")
    );
}

#[test]
fn progress_estimate_and_notice_match_the_export_notification() {
    let estimate = export(json!({
        "op": "progressEstimate",
        "units": 4,
        "completed": 1,
        "unitFraction": 0.5,
        "activeMillis": 10000,
    }));
    assert_eq!(estimate, json!({ "progress": 0.375, "etaSeconds": 16 }));

    let notice = |last_percent: Value| {
        export(json!({
            "op": "progressNotice",
            "progress": 0.5,
            "etaSeconds": 125,
            "note": "Encoding part 2 of 3",
            "lastPercent": last_percent,
        }))
    };
    assert_eq!(
        notice(Value::Null),
        json!({ "percent": 50, "etaSeconds": 125, "note": "Encoding part 2 of 3" })
    );
    assert_eq!(notice(json!(50)), Value::Null);
    assert_eq!(
        export(json!({
            "op": "progressNotice",
            "progress": 0.01,
            "etaSeconds": null,
            "note": null,
            "lastPercent": null,
        })),
        json!({ "percent": 1, "etaSeconds": null, "note": null })
    );
}

#[test]
fn interrupted_runs_pause_and_failed_runs_discard_their_output() {
    assert_eq!(
        export(json!({ "op": "timeoutPauses", "timedOut": true, "pipelineFinished": false })),
        json!(true)
    );
    assert_eq!(
        export(json!({ "op": "timeoutPauses", "timedOut": true, "pipelineFinished": true })),
        json!(false)
    );
    assert_eq!(
        export(json!({ "op": "settleOutcome", "kind": "paused" })),
        json!({ "keepsJob": true, "discardsOutput": false })
    );
    assert_eq!(
        export(json!({ "op": "settleOutcome", "kind": "failed" })),
        json!({ "keepsJob": false, "discardsOutput": true })
    );
    assert_eq!(
        export(json!({ "op": "launchStep", "crashed": true, "busy": false, "hasPending": true })),
        json!("pauseAfterCrash")
    );
    assert_eq!(
        export(json!({ "op": "launchStep", "crashed": false, "busy": false, "hasPending": true })),
        json!("resume")
    );
}

#[test]
fn checkpoint_accepts_only_unchanged_chunks_of_the_same_export() {
    let file = json!({ "bytes": 10, "sha256": "aa" });
    let fresh =
        export(json!({ "op": "checkpointOpen", "stored": null, "key": "k", "sources": "s" }));
    let recorded = export(json!({
        "op": "checkpointRecord",
        "manifest": fresh,
        "chunk": 0,
        "file": file,
    }));
    let has = |file: Value| {
        export(json!({
            "op": "checkpointHas",
            "manifest": recorded,
            "chunk": 0,
            "file": file,
        }))
    };
    assert_eq!(has(file.clone()), json!(true));
    assert_eq!(has(json!({ "bytes": 10, "sha256": "bb" })), json!(false));
    assert_eq!(
        export(json!({
            "op": "checkpointOpen",
            "stored": recorded,
            "key": "k",
            "sources": "other",
        })),
        json!(r#"{"key":"k","sources":"other","chunks":{},"audio":null}"#)
    );
}

fn project_with_media() -> Value {
    json!({
        "media": [
            { "id": "a", "name": "a.mov", "uri": "content://reel/a.mov" },
            { "id": "b", "name": "b.mov", "uri": "content://reel/b.mov", "offline": true },
            { "id": "c", "name": "", "uri": "content://reel/c.mov" },
        ],
        "activeSequenceId": "sequence-main",
        "sequences": [{
            "id": "sequence-main",
            "tracks": [{
                "id": "v1",
                "kind": "video",
                "clips": [
                    { "id": "c1", "kind": "media", "mediaId": "a" },
                    { "id": "c2", "kind": "media", "mediaId": "b" },
                    { "id": "c3", "kind": "media", "mediaId": "c" },
                ],
            }],
        }],
    })
}

#[test]
fn offline_or_unreadable_originals_are_listed_by_name() {
    let project = project_with_media();
    assert_eq!(
        export(json!({ "op": "neededSources", "project": project })),
        json!([
            { "name": "a.mov", "uri": "content://reel/a.mov" },
            { "name": "b.mov", "uri": "content://reel/b.mov" },
            { "name": "content://reel/c.mov", "uri": "content://reel/c.mov" },
        ])
    );
    assert_eq!(
        export(json!({
            "op": "missingSources",
            "project": project,
            "readable": ["content://reel/a.mov", "content://reel/c.mov"],
        })),
        json!([{ "name": "b.mov", "uri": "content://reel/b.mov" }])
    );
}

#[test]
fn timeline_maps_between_timeline_time_and_segment_position() {
    let timeline = json!({ "startsUs": [0, 1_000_000, 3_000_000], "speeds": [1.0, 2.0, 1.0] });
    assert_eq!(
        playback(json!({ "op": "timelineIndex", "timeline": timeline, "timeUs": 2_500_000 })),
        json!(1)
    );
    assert_eq!(
        playback(json!({
            "op": "timelineOffsetMs",
            "timeline": timeline,
            "index": 1,
            "timeUs": 2_500_000,
        })),
        json!(3000)
    );
    assert_eq!(
        playback(json!({
            "op": "timelineProjectUs",
            "timeline": timeline,
            "index": 1,
            "positionMs": 3000,
        })),
        json!(2_500_000)
    );
    assert_eq!(
        playback(json!({ "op": "stillDurationMs", "durationUs": 0 })),
        json!(1)
    );
}

#[test]
fn window_position_and_end_of_clip_follow_the_preview_window() {
    assert_eq!(
        playback(json!({
            "op": "windowPosition",
            "windowStartUs": 1_000_000,
            "windowDurationUs": 5_000_000,
            "positionMs": 2000,
        })),
        json!(3_000_000)
    );
    assert_eq!(
        playback(json!({ "op": "windowOffsetMs", "originUs": 1_000_000, "positionUs": 3_000_000 })),
        json!(2000)
    );
    assert_eq!(
        playback(json!({ "op": "isAtEnd", "positionMs": 990, "durationMs": 1000 })),
        json!(true)
    );
    assert_eq!(
        playback(json!({ "op": "isAtEnd", "positionMs": 900, "durationMs": 1000 })),
        json!(false)
    );
}

#[test]
fn stall_is_reported_only_after_the_buffering_limit() {
    assert_eq!(
        playback(json!({ "op": "stallStep", "waiting": true, "sinceMs": null, "nowMs": 1000 })),
        json!({ "sinceMs": 1000, "stalled": false })
    );
    assert_eq!(
        playback(json!({ "op": "stallStep", "waiting": true, "sinceMs": 1000, "nowMs": 7000 })),
        json!({ "sinceMs": null, "stalled": true })
    );
}

fn engine_step(
    layered: bool,
    decoder_affected: bool,
    fallback_active: bool,
    engine_supports: bool,
) -> Value {
    playback(json!({
        "op": "engineStep",
        "situation": {
            "layered": layered,
            "decoderAffected": decoder_affected,
            "fallbackActive": fallback_active,
            "failedLayered": false,
            "projectChanged": false,
            "engineSupports": engine_supports,
        },
    }))
}

#[test]
fn layered_projects_fall_back_when_the_default_decoder_is_affected() {
    assert_eq!(
        engine_step(true, true, false, true),
        json!("fallbackLayered")
    );
    assert_eq!(engine_step(false, false, true, true), json!("keep"));
    assert_eq!(
        engine_step(false, false, false, false),
        json!("replaceComposition")
    );
}

#[test]
fn audio_gain_and_drift_tolerance_follow_the_mix_rules() {
    let attenuation =
        playback(json!({ "op": "attenuation", "clipGainDb": -20.0, "trackGainDb": 0.0 }));
    assert!((attenuation.as_f64().unwrap() - 0.1).abs() < 1e-6);
    assert_eq!(
        playback(json!({ "op": "attenuation", "clipGainDb": 6.0, "trackGainDb": 0.0 })),
        json!(1.0)
    );
    assert_eq!(
        playback(json!({ "op": "driftToleranceUs", "fpsNum": 30, "fpsDen": 1 })),
        json!(40_000)
    );
    assert_eq!(
        playback(json!({ "op": "driftToleranceUs", "fpsNum": 24, "fpsDen": 1 })),
        json!(41_666)
    );
    assert_eq!(
        playback(json!({
            "op": "needsRealign",
            "positionUs": 1_000_000,
            "masterUs": 1_040_001,
            "toleranceUs": 40_000,
        })),
        json!(true)
    );
    assert_eq!(
        playback(json!({
            "op": "playbackRate",
            "clip": { "speed": 2.0, "preservePitch": false },
        })),
        json!({ "speed": 2.0, "pitch": 2.0 })
    );
}

#[test]
fn two_visible_picture_tracks_need_layered_preview() {
    let project = json!({
        "media": [{ "id": "a", "name": "a", "uri": "content://a" }],
        "activeSequenceId": "sequence-main",
        "sequences": [{
            "id": "sequence-main",
            "tracks": [
                {
                    "id": "v1",
                    "kind": "video",
                    "clips": [{ "id": "c1", "kind": "media", "mediaId": "a", "startUs": 0, "durationUs": 1000 }],
                },
                {
                    "id": "v2",
                    "kind": "video",
                    "clips": [{ "id": "c2", "kind": "media", "mediaId": "a", "startUs": 0, "durationUs": 1000 }],
                },
            ],
        }],
    });
    assert_eq!(
        playback(json!({ "op": "needsLayering", "project": project })),
        json!(true)
    );
}

fn audio_project(speed: f64) -> Value {
    json!({
        "media": [{ "id": "a", "name": "a", "uri": "content://a", "kind": "audio", "hasAudio": true }],
        "activeSequenceId": "sequence-main",
        "sequences": [{
            "id": "sequence-main",
            "tracks": [{
                "id": "a1",
                "kind": "audio",
                "clips": [{
                    "id": "c1",
                    "kind": "media",
                    "mediaId": "a",
                    "startUs": 0,
                    "durationUs": 1000,
                    "speed": speed,
                }],
            }],
        }],
    })
}

#[test]
fn the_engine_mixes_unchanged_speed_audio_and_retimed_audio() {
    let mixes =
        |speed| playback(json!({ "op": "engineMixesAudio", "project": audio_project(speed) }));
    assert_eq!(mixes(1.0), json!(true));
    assert_eq!(mixes(2.0), json!(true));
    assert_eq!(mixes(0.0), json!(false));
}

#[test]
fn only_a_lost_audio_focus_pauses_preview() {
    let pauses = |change| playback(json!({ "op": "pausesOnFocusChange", "change": change }));
    assert_eq!(pauses(-1), json!(true));
    assert_eq!(pauses(-2), json!(true));
    assert_eq!(pauses(-3), json!(false));
    assert_eq!(pauses(1), json!(false));
}
