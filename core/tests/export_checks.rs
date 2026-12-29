use framewell_core::export::call;
use framewell_core::export::output_integrity::check;
use serde_json::{Value, json};

const FRAME_US: i64 = 100_000;
const ACCESS_UNIT_US: i64 = 21_333;
const PRIMING_US: i64 = 44_000;

fn expectation(frames: i64) -> Value {
    json!({
        "rate": { "num": 10, "den": 1 },
        "durationUs": frames * FRAME_US,
        "frames": frames,
        "hasAudio": false,
        "raster": null,
        "target": delivery_target(1),
    })
}

fn with_audio(mut expectation: Value) -> Value {
    expectation["hasAudio"] = json!(true);
    expectation
}

fn timeline() -> Value {
    json!({
        "audioSampleRate": 48000,
        "audioChannels": 2,
        "raster": { "width": 1080, "height": 1920 },
        "evidence": delivery_evidence(1),
    })
}

fn run(expectation: Value, timeline: Value, video: Vec<i64>, audio: Vec<i64>) -> Value {
    let request = json!({ "expectation": expectation, "timeline": timeline }).to_string();
    check(&request, video, audio).expect("the check request is well formed")
}

fn ten_frames() -> Vec<i64> {
    (0_i64..10).map(|index| index * FRAME_US).collect()
}

fn aac_stream(start_us: i64, count: i64) -> Vec<i64> {
    (0..count)
        .map(|index| start_us + index * ACCESS_UNIT_US)
        .collect()
}

fn audio_run(audio: Vec<i64>) -> Value {
    run(with_audio(expectation(10)), timeline(), ten_frames(), audio)
}

fn delivery_target(transfer: u8) -> Value {
    let hdr = transfer != 1;
    let primaries = if hdr { 9 } else { 1 };
    let depth = if hdr { 10 } else { 8 };
    let profile = if hdr { 2 } else { 1 };
    json!({
        "container": "mp4", "mime": "video/hevc", "primaries": primaries,
        "transfer": transfer, "matrix": primaries, "fullRange": false, "depth": depth,
        "subsampling": 1, "profile": profile, "androidProfile": profile,
        "requireContainerColour": true, "metadataPolicy": "omitUnverified",
        "peakNits": if hdr { 1000 } else { 100 }, "intent": "finalExport",
    })
}

fn delivery_evidence(transfer: u8) -> Value {
    let target = delivery_target(transfer);
    let signal = json!({
        "primaries": target["primaries"], "transfer": target["transfer"], "matrix": target["matrix"],
        "fullRange": false,
    });
    json!({
        "file": {
            "container": "mp4", "samples": 10,
            "tracks": [{
                "mime": "video/hevc", "containerColour": [signal],
                "headers": [{ "profile": target["profile"], "depth": target["depth"], "subsampling": 1, "signal": signal }],
                "hdrMetadata": false, "displayRotation": 0
            }]
        },
        "decode": {
            "samples": 10, "firstUs": 0, "lastUs": 900_000, "formatChanges": [],
            "timestampsUs": ten_frames(),
        }
    })
}

fn delivery_check(transfer: u8, evidence: Value) -> Value {
    let mut expected = expectation(10);
    expected["target"] = delivery_target(transfer);
    let mut actual = timeline();
    actual["evidence"] = evidence;
    run(expected, actual, ten_frames(), Vec::new())
}

fn assert_delivery(issue: Value, field: &str, reason: &str) {
    assert_eq!(issue["type"], "delivery", "{issue}");
    assert_eq!(issue["hold"]["field"], field, "{issue}");
    assert_eq!(issue["hold"]["reason"], reason, "{issue}");
}

fn assert_integrity_issue(mut issue: Value, details: Value, field: &str, source: &str) {
    let hold = issue
        .as_object_mut()
        .expect("issue object")
        .remove("hold")
        .expect("issue hold");
    assert_eq!(issue, details);
    assert_eq!(hold["field"], field);
    assert_eq!(hold["source"], source);
    assert_eq!(hold["recovery"], "retryAfterFix");
}

#[test]
fn conforming_timeline_in_any_order_has_no_issue() {
    let mut video = ten_frames();
    video.reverse();
    let result = run(
        with_audio(expectation(10)),
        timeline(),
        video,
        aac_stream(0, 47),
    );
    assert_eq!(result, Value::Null);
}

#[test]
fn half_frame_of_jitter_is_tolerated() {
    let video = vec![0, 100_000, 250_000];
    let mut actual = timeline();
    actual["evidence"]["file"]["samples"] = json!(3);
    actual["evidence"]["decode"] = json!({
        "samples": 3, "firstUs": 0, "lastUs": 250_000, "formatChanges": [], "timestampsUs": video
    });
    assert_eq!(run(expectation(3), actual, video, Vec::new()), Value::Null);
}

#[test]
fn delivery_accepts_only_the_requested_transfer() {
    assert_eq!(delivery_check(16, delivery_evidence(16)), Value::Null);
    assert_eq!(delivery_check(18, delivery_evidence(18)), Value::Null);
    assert_delivery(
        delivery_check(16, delivery_evidence(18)),
        "transfer",
        "mismatch",
    );
    assert_delivery(
        delivery_check(18, delivery_evidence(16)),
        "transfer",
        "mismatch",
    );
}

#[test]
fn delivery_findings_name_the_range_and_route_they_affect() {
    let mut expected = expectation(10);
    expected["target"] = delivery_target(16);
    expected["range"] = json!({ "startUs": 0, "endUs": 1_000_000 });
    expected["route"] = json!("hdr-route");
    let mut actual = timeline();
    actual["evidence"] = delivery_evidence(18);
    let issue = run(expected, actual, ten_frames(), Vec::new());
    assert_delivery(issue.clone(), "transfer", "mismatch");
    assert_eq!(
        issue["hold"]["range"],
        json!({ "startUs": 0, "endUs": 1_000_000 })
    );
    assert_eq!(issue["hold"]["route"], json!("hdr-route"));
}

#[test]
fn an_output_that_is_rotated_or_has_an_unreadable_matrix_holds_output() {
    let mut rotated = delivery_evidence(16);
    rotated["file"]["tracks"][0]["displayRotation"] = json!(90);
    assert_delivery(delivery_check(16, rotated), "displayRotation", "mismatch");

    let mut unreadable = delivery_evidence(16);
    unreadable["file"]["tracks"][0]["displayRotation"] = Value::Null;
    assert_delivery(
        delivery_check(16, unreadable),
        "displayRotation",
        "unsupported",
    );
}

#[test]
fn ambiguous_and_contradictory_colour_evidence_holds_output() {
    let mut unknown = delivery_evidence(16);
    unknown["file"]["tracks"][0]["containerColour"] = json!([]);
    unknown["file"]["tracks"][0]["headers"][0]["signal"] = json!({});
    unknown["android"] = json!({"standard": 0, "transfer": 0, "hdrStatic": false});
    assert_delivery(delivery_check(16, unknown), "primaries", "missing");

    let mut contradictory = delivery_evidence(16);
    contradictory["file"]["tracks"][0]["headers"][0]["signal"]["transfer"] = json!(18);
    let issue = delivery_check(16, contradictory);
    assert_eq!(
        issue["hold"]["expected"],
        json!({"kind": "code", "value": "pq"})
    );
    assert_eq!(
        issue["hold"]["observed"],
        json!({"kind": "code", "value": "hlg"})
    );
    assert_eq!(issue["hold"]["source"], "bitstream");
    assert_delivery(issue, "transfer", "contradictory");
}

#[test]
fn wrong_primaries_range_matrix_or_coded_depth_hold_output() {
    for (target, field, value) in [
        (1, "primaries", json!(9)),
        (1, "fullRange", json!(true)),
        (16, "matrix", json!(1)),
    ] {
        let mut evidence = delivery_evidence(target);
        evidence["file"]["tracks"][0]["containerColour"][0][field] = value.clone();
        evidence["file"]["tracks"][0]["headers"][0]["signal"][field] = value;
        let reported_field = if field == "fullRange" { "range" } else { field };
        assert_delivery(delivery_check(target, evidence), reported_field, "mismatch");
    }
    let mut eight_bit = delivery_evidence(16);
    eight_bit["file"]["tracks"][0]["headers"][0]["depth"] = json!(8);
    eight_bit["android"] = json!({"profile": 2, "hdrStatic": false});
    assert_delivery(delivery_check(16, eight_bit), "depth", "mismatch");
}

#[test]
fn android_colour_standard_matrix_must_agree_with_the_coded_signal() {
    let mut evidence = delivery_evidence(16);
    evidence["android"] = json!({"standard": 7, "transfer": 6, "range": 2, "hdrStatic": false});
    let issue = delivery_check(16, evidence);
    assert_eq!(
        issue["hold"]["expected"],
        json!({"kind": "code", "value": "bt2020Ncl"})
    );
    assert_eq!(
        issue["hold"]["observed"],
        json!({"kind": "number", "value": 10})
    );
    assert_eq!(issue["hold"]["source"], "androidMediaFormat");
    assert_delivery(issue, "matrix", "contradictory");

    let mut matching = delivery_evidence(16);
    matching["android"] = json!({"standard": 6, "transfer": 6, "range": 2, "hdrStatic": false});
    assert_eq!(delivery_check(16, matching), Value::Null);
}

#[test]
fn decoder_output_colour_tags_must_match_the_delivery_target() {
    let mut evidence = delivery_evidence(16);
    evidence["decode"]["formatChanges"] = json!([{
        "mime": "video/hevc",
        "standard": 1,
        "transfer": 6,
        "range": 2,
        "hdrStatic": false,
    }]);
    let issue = delivery_check(16, evidence);
    assert_delivery(issue.clone(), "primaries", "mismatch");
    assert_eq!(issue["hold"]["source"], "decoder");
}

#[test]
fn decoder_format_changes_at_stream_boundaries_hold_the_delivery() {
    let mut evidence = delivery_evidence(16);
    evidence["decode"]["formatChanges"] = json!([
        {
            "mime": "video/hevc",
            "standard": 6,
            "transfer": 6,
            "range": 2,
            "width": 1920,
            "height": 1080,
            "hdrStatic": false
        },
        {
            "mime": "video/hevc",
            "standard": 6,
            "transfer": 6,
            "range": 2,
            "width": 1280,
            "height": 720,
            "hdrStatic": false
        }
    ]);
    let issue = delivery_check(16, evidence);
    assert_delivery(issue, "decoderFormat", "mismatch");
}

#[test]
fn an_unspecified_platform_standard_is_unspecified_and_an_unexposed_one_is_missing() {
    let mut expected = expectation(10);
    expected["target"]["requireContainerColour"] = json!(false);
    let mut evidence = delivery_evidence(1);
    evidence["file"]["tracks"][0]["containerColour"][0]["matrix"] = Value::Null;
    evidence["file"]["tracks"][0]["headers"][0]["signal"]["matrix"] = Value::Null;
    evidence["android"] = json!({"standard": 0, "transfer": 3, "range": 2, "hdrStatic": false});
    let mut actual = timeline();
    actual["evidence"] = evidence.clone();
    assert_delivery(
        run(expected.clone(), actual.clone(), ten_frames(), Vec::new()),
        "matrix",
        "unspecified",
    );

    evidence["android"] = json!({"transfer": 3, "range": 2, "hdrStatic": false});
    actual["evidence"] = evidence;
    assert_delivery(
        run(expected, actual, ten_frames(), Vec::new()),
        "matrix",
        "missing",
    );
}

#[test]
fn an_hdr_target_without_any_matrix_holds_as_missing() {
    let mut evidence = delivery_evidence(16);
    evidence["file"]["tracks"][0]["containerColour"][0]["matrix"] = Value::Null;
    evidence["file"]["tracks"][0]["headers"][0]["signal"]["matrix"] = Value::Null;
    assert_delivery(delivery_check(16, evidence), "matrix", "missing");
}

#[test]
fn final_mux_must_retain_mandatory_fields_and_faulted_chunks_do_not_pass() {
    let mut dropped = delivery_evidence(16);
    dropped["file"]["tracks"][0]["containerColour"][0]["matrix"] = json!(2);
    assert_delivery(delivery_check(16, dropped), "matrix", "unspecified");

    let mut optional = delivery_evidence(16);
    optional["file"]["tracks"][0]["headers"][0]["signal"]["matrix"] = json!(2);
    assert_eq!(delivery_check(16, optional), Value::Null);

    let mut faulted = delivery_evidence(16);
    faulted["faults"] = json!([{"clipId": "clip", "stages": ["grade"]}]);
    assert_delivery(delivery_check(16, faulted), "requiredEffect", "failed");
}

#[test]
fn a_faulted_chunk_names_the_clip_stage_renderer_and_range() {
    let mut faulted = delivery_evidence(16);
    faulted["faults"] = json!([{
        "clipId": "clip-a", "stage": "grade", "backend": "media3",
        "startUs": 1_000_000, "endUs": 2_000_000, "severity": "refused",
        "cause": "notDrawn", "reason": "notDrawn"
    }]);
    let issue = delivery_check(16, faulted);
    assert_eq!(issue["type"], "requiredStage", "{issue}");
    assert_eq!(issue["clipId"], "clip-a", "{issue}");
    assert_eq!(issue["stage"], "grade", "{issue}");
    assert_eq!(issue["renderer"], "media3", "{issue}");
    assert_eq!(issue["hold"]["field"], "requiredEffect", "{issue}");
    assert_eq!(issue["hold"]["range"]["startUs"], 1_000_000, "{issue}");
    assert_eq!(issue["hold"]["range"]["endUs"], 2_000_000, "{issue}");
}

#[test]
fn audio_only_skips_video_evidence_and_still_checks_audio() {
    let mut expected = with_audio(expectation(0));
    expected["durationUs"] = json!(1_000_000);
    expected["audioOnly"] = json!(true);
    expected["target"] = Value::Null;
    let mut actual = timeline();
    actual["evidence"] = json!({});
    assert_eq!(
        run(expected.clone(), actual.clone(), vec![], aac_stream(0, 47)),
        Value::Null
    );
    assert_integrity_issue(
        run(expected, actual, vec![], vec![]),
        json!({"type": "audioMissing"}),
        "audio",
        "encodedAudio",
    );
}

#[test]
fn frame_count_mismatch_is_reported() {
    let result = run(expectation(11), timeline(), ten_frames(), Vec::new());
    assert_integrity_issue(
        result,
        json!({ "type": "frameCount", "found": 10, "expected": 11 }),
        "sampleCount",
        "encodedVideo",
    );
}

#[test]
fn repeated_frame_is_reported() {
    let result = run(
        expectation(3),
        timeline(),
        vec![0, 100_000, 100_000],
        Vec::new(),
    );
    assert_integrity_issue(
        result,
        json!({ "type": "repeatedFrame", "atUs": 100_000 }),
        "frameTiming",
        "encodedVideo",
    );
}

#[test]
fn frame_more_than_half_a_frame_off_grid_is_reported() {
    let video = vec![0, 100_000, 260_000];
    let result = run(expectation(3), timeline(), video, Vec::new());
    let issue = json!({
        "type": "offGridFrame",
        "atUs": 260_000,
        "offsetUs": 60_000,
        "frameUs": 50_000,
    });
    assert_integrity_issue(result, issue, "frameTiming", "encodedVideo");
}

#[test]
fn duration_drift_beyond_one_frame_is_reported() {
    let mut expected = expectation(5);
    expected["durationUs"] = json!(1_000_000);
    let video = (0_i64..5).map(|index| index * FRAME_US).collect();
    let result = run(expected, timeline(), video, Vec::new());
    let issue = json!({ "type": "duration", "actualUs": 500_000, "plannedUs": 1_000_000 });
    assert_integrity_issue(result, issue, "duration", "encodedVideo");
}

#[test]
fn expected_audio_without_samples_is_reported() {
    assert_integrity_issue(
        audio_run(Vec::new()),
        json!({ "type": "audioMissing" }),
        "audio",
        "encodedAudio",
    );
}

#[test]
fn raster_mismatch_is_reported() {
    let mut expected = expectation(10);
    expected["raster"] = json!({ "width": 1080, "height": 1920 });
    let mut actual = timeline();
    actual["raster"] = json!({ "width": 720, "height": 1280 });
    let result = run(expected, actual, ten_frames(), Vec::new());
    let found = json!({ "width": 720, "height": 1280 });
    let wanted = json!({ "width": 1080, "height": 1920 });
    assert_integrity_issue(
        result,
        json!({ "type": "raster", "found": found, "expected": wanted }),
        "raster",
        "encodedVideo",
    );
}

#[test]
fn audio_offset_by_one_second_fails_with_equal_span() {
    let issue = json!({ "type": "audioStart", "offsetUs": 1_000_000, "limitUs": FRAME_US });
    assert_integrity_issue(
        audio_run(aac_stream(1_000_000, 47)),
        issue,
        "audioStart",
        "encodedAudio",
    );
}

#[test]
fn audio_starting_far_late_or_early_fails() {
    let late = json!({ "type": "audioStart", "offsetUs": 200_000, "limitUs": FRAME_US });
    let early_limit = FRAME_US + PRIMING_US;
    let early = json!({ "type": "audioStart", "offsetUs": -200_000, "limitUs": early_limit });
    assert_integrity_issue(
        audio_run(aac_stream(200_000, 47)),
        late,
        "audioStart",
        "encodedAudio",
    );
    assert_integrity_issue(
        audio_run(aac_stream(-200_000, 47)),
        early,
        "audioStart",
        "encodedAudio",
    );
}

#[test]
fn audio_ending_early_is_reported() {
    let offset_us = 23 * ACCESS_UNIT_US - 1_000_000;
    let issue = json!({ "type": "audioEnd", "offsetUs": offset_us, "limitUs": FRAME_US });
    assert_integrity_issue(
        audio_run(aac_stream(0, 23)),
        issue,
        "audioEnd",
        "encodedAudio",
    );
}

#[test]
fn audio_gap_is_reported() {
    let audio: Vec<i64> = (0_i64..47)
        .filter(|&index| index != 20)
        .map(|index| index * ACCESS_UNIT_US)
        .collect();
    let gap_at = 20 * ACCESS_UNIT_US;
    let issue = json!({ "type": "audioGap", "atUs": gap_at, "gapUs": ACCESS_UNIT_US });
    assert_integrity_issue(audio_run(audio), issue, "audioGap", "encodedAudio");
}

#[test]
fn duplicate_audio_timestamp_is_reported() {
    let mut audio = aac_stream(0, 47);
    audio[2] = audio[1];
    assert_integrity_issue(
        audio_run(audio),
        json!({ "type": "audioOrder", "atUs": ACCESS_UNIT_US }),
        "audioOrder",
        "encodedAudio",
    );
}

#[test]
fn aac_priming_before_start_and_padding_after_end_pass() {
    assert_eq!(audio_run(aac_stream(-PRIMING_US, 50)), Value::Null);
}

fn plan(start_us: i64, end_us: i64, num: i64, den: i64) -> Value {
    let range = json!({ "startUs": start_us, "endUs": end_us });
    let rate = json!({ "num": num, "den": den });
    let request = json!({ "op": "planChunks", "range": range, "rate": rate });
    call(request).expect("planChunks succeeds")
}

#[test]
fn range_is_split_into_ten_second_chunks_with_a_shorter_tail() {
    let expected = json!([
        { "index": 0, "startUs": 2_000_000, "endUs": 12_000_000 },
        { "index": 1, "startUs": 12_000_000, "endUs": 22_000_000 },
        { "index": 2, "startUs": 22_000_000, "endUs": 27_000_000 },
    ]);
    assert_eq!(plan(2_000_000, 27_000_000, 30, 1), expected);
}

#[test]
fn drop_frame_rates_cut_chunks_on_whole_frames() {
    let expected = json!([
        { "index": 0, "startUs": 0, "endUs": 10_010_000 },
        { "index": 1, "startUs": 10_010_000, "endUs": 20_020_000 },
        { "index": 2, "startUs": 20_020_000, "endUs": 25_000_000 },
    ]);
    assert_eq!(plan(0, 25_000_000, 30_000, 1_001), expected);
}

#[test]
fn empty_range_yields_no_chunks() {
    assert_eq!(plan(5_000_000, 5_000_000, 30, 1), json!([]));
}

fn pending_after(checkpointed: Value) -> Value {
    let spans = json!([
        { "index": 0, "startUs": 0, "endUs": 10_000_000 },
        { "index": 1, "startUs": 10_000_000, "endUs": 20_000_000 },
        { "index": 2, "startUs": 20_000_000, "endUs": 30_000_000 },
    ]);
    let request = json!({ "op": "pendingChunks", "spans": spans, "checkpointed": checkpointed });
    call(request).expect("pendingChunks succeeds")
}

#[test]
fn resume_renders_only_chunks_without_a_valid_checkpoint() {
    let last = json!([{ "index": 2, "startUs": 20_000_000, "endUs": 30_000_000 }]);
    let middle = json!([{ "index": 1, "startUs": 10_000_000, "endUs": 20_000_000 }]);
    assert_eq!(pending_after(json!([0, 1])), last);
    assert_eq!(pending_after(json!([0, 2])), middle);
}

fn snap(start_us: i64, end_us: i64, sequence_duration_us: i64) -> Value {
    let range = json!({ "startUs": start_us, "endUs": end_us });
    let request = json!({
        "op": "snapRange",
        "range": range,
        "rate": { "num": 30, "den": 1 },
        "sequenceDurationUs": sequence_duration_us,
    });
    call(request).expect("snapRange succeeds")
}

#[test]
fn range_snaps_to_frame_boundaries_and_clamps_to_the_sequence() {
    let snapped = json!({ "startUs": 33_333, "endUs": 1_033_333 });
    assert_eq!(snap(10_000, 1_010_000, 2_000_000), snapped);
    assert_eq!(
        snap(0, 5_000_000, 2_000_000),
        json!({ "startUs": 0, "endUs": 2_000_000 })
    );
}

fn output_size(width: i64, height: i64, short_edge: i64, exact: bool, delivery: bool) -> Value {
    let request = json!({
        "op": "outputSize",
        "sourceWidth": width,
        "sourceHeight": height,
        "shortEdge": short_edge,
        "exact": exact,
        "deliveryTarget": delivery,
    });
    call(request).expect("outputSize succeeds")
}

#[test]
fn inexact_presets_scale_to_their_short_edge() {
    let request = json!({
        "op": "heightLimit",
        "sourceWidth": 1920,
        "sourceHeight": 1080,
        "shortEdge": 720,
    });
    assert_eq!(call(request).expect("heightLimit succeeds"), json!(720));
    let uhd = json!({ "width": 3840, "height": 2160 });
    assert_eq!(
        output_size(1920, 1080, 720, false, false),
        json!({ "width": 1280, "height": 720 })
    );
    assert_eq!(output_size(3840, 2160, 2160, false, false), uhd);
}

#[test]
fn delivery_presets_output_their_short_edge_on_their_aspect_only() {
    assert_eq!(
        output_size(1080, 1920, 720, true, true),
        json!({ "width": 720, "height": 1280 })
    );
    assert_eq!(
        output_size(1440, 2560, 1440, true, true),
        json!({ "width": 1440, "height": 2560 })
    );
    assert_eq!(output_size(1920, 1080, 720, true, true), Value::Null);
}

#[test]
fn playhead_follows_the_fraction_of_a_chunk() {
    let request = json!({
        "op": "chunkPlayhead",
        "span": { "index": 0, "startUs": 2_000_000, "endUs": 12_000_000 },
        "fraction": 0.5,
    });
    assert_eq!(
        call(request).expect("chunkPlayhead succeeds"),
        json!(7_000_000)
    );
}

#[test]
fn unspecified_hdr_signalling_is_held_as_unverified() {
    let mut evidence = delivery_evidence(16);
    evidence["file"]["tracks"][0]["containerColour"][0]["primaries"] = json!(2);
    evidence["file"]["tracks"][0]["containerColour"][0]["transfer"] = json!(2);
    evidence["file"]["tracks"][0]["headers"][0]["signal"]["primaries"] = json!(2);
    evidence["file"]["tracks"][0]["headers"][0]["signal"]["transfer"] = json!(2);
    assert_delivery(delivery_check(16, evidence), "primaries", "unspecified");
}

#[test]
fn every_delivery_route_fails_its_wrong_colour_controls_for_the_expected_reason() {
    for transfer in [1u8, 16, 18] {
        let wrong = if transfer == 1 { json!(9) } else { json!(1) };
        for (field, value) in [
            ("primaries", wrong.clone()),
            ("fullRange", json!(true)),
            ("matrix", wrong),
        ] {
            let mut evidence = delivery_evidence(transfer);
            evidence["file"]["tracks"][0]["containerColour"][0][field] = value.clone();
            evidence["file"]["tracks"][0]["headers"][0]["signal"][field] = value;
            let reported_field = if field == "fullRange" { "range" } else { field };
            assert_delivery(
                delivery_check(transfer, evidence),
                reported_field,
                "mismatch",
            );
        }
        if transfer != 1 {
            let other = if transfer == 16 { 18 } else { 16 };
            assert_delivery(
                delivery_check(transfer, delivery_evidence(other)),
                "transfer",
                "mismatch",
            );
            let mut eight_bit = delivery_evidence(transfer);
            eight_bit["file"]["tracks"][0]["headers"][0]["depth"] = json!(8);
            eight_bit["android"] = json!({"profile": 2, "hdrStatic": false});
            assert_delivery(delivery_check(transfer, eight_bit), "depth", "mismatch");
        }
    }
}
