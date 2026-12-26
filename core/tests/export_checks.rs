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
        "hdr": false,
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
        "colour": { "standard": "OTHER", "transfer": "OTHER" },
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

fn colour_check(hdr: bool, standard: &str, transfer: &str) -> Value {
    let mut expected = expectation(10);
    expected["hdr"] = json!(hdr);
    let mut tagged = timeline();
    tagged["colour"] = json!({ "standard": standard, "transfer": transfer });
    run(expected, tagged, ten_frames(), Vec::new())
}

fn colour_issue(expected_hdr: bool, standard: &str, transfer: &str) -> Value {
    let found = json!({ "standard": standard, "transfer": transfer });
    json!({ "type": "colour", "issue": { "expectedHdr": expected_hdr, "found": found } })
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
    assert_eq!(
        run(expectation(3), timeline(), video, Vec::new()),
        Value::Null
    );
}

#[test]
fn colour_tags_must_match_the_expected_dynamic_range() {
    assert_eq!(colour_check(true, "BT2020", "HLG"), Value::Null);
    assert_eq!(colour_check(true, "BT2020", "PQ"), Value::Null);
    assert_eq!(colour_check(true, "OTHER", "OTHER"), Value::Null);
    assert_eq!(colour_check(true, "OTHER", "HLG"), Value::Null);
    assert_eq!(colour_check(false, "BT709", "SDR"), Value::Null);
    assert_eq!(colour_check(false, "OTHER", "OTHER"), Value::Null);
    assert_eq!(
        colour_check(true, "BT709", "SDR"),
        colour_issue(true, "BT709", "SDR")
    );
    assert_eq!(
        colour_check(true, "BT709", "HLG"),
        colour_issue(true, "BT709", "HLG")
    );
    assert_eq!(
        colour_check(false, "BT2020", "HLG"),
        colour_issue(false, "BT2020", "HLG")
    );
    assert_eq!(
        colour_check(false, "BT2020", "PQ"),
        colour_issue(false, "BT2020", "PQ")
    );
}

#[test]
fn frame_count_mismatch_is_reported() {
    let result = run(expectation(11), timeline(), ten_frames(), Vec::new());
    assert_eq!(
        result,
        json!({ "type": "frameCount", "found": 10, "expected": 11 })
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
    assert_eq!(result, json!({ "type": "repeatedFrame", "atUs": 100_000 }));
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
    assert_eq!(result, issue);
}

#[test]
fn duration_drift_beyond_one_frame_is_reported() {
    let mut expected = expectation(5);
    expected["durationUs"] = json!(1_000_000);
    let video = (0_i64..5).map(|index| index * FRAME_US).collect();
    let result = run(expected, timeline(), video, Vec::new());
    let issue = json!({ "type": "duration", "actualUs": 500_000, "plannedUs": 1_000_000 });
    assert_eq!(result, issue);
}

#[test]
fn expected_audio_without_samples_is_reported() {
    assert_eq!(audio_run(Vec::new()), json!({ "type": "audioMissing" }));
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
    assert_eq!(
        result,
        json!({ "type": "raster", "found": found, "expected": wanted })
    );
}

#[test]
fn audio_offset_by_one_second_fails_with_equal_span() {
    let issue = json!({ "type": "audioStart", "offsetUs": 1_000_000, "limitUs": FRAME_US });
    assert_eq!(audio_run(aac_stream(1_000_000, 47)), issue);
}

#[test]
fn audio_starting_far_late_or_early_fails() {
    let late = json!({ "type": "audioStart", "offsetUs": 200_000, "limitUs": FRAME_US });
    let early_limit = FRAME_US + PRIMING_US;
    let early = json!({ "type": "audioStart", "offsetUs": -200_000, "limitUs": early_limit });
    assert_eq!(audio_run(aac_stream(200_000, 47)), late);
    assert_eq!(audio_run(aac_stream(-200_000, 47)), early);
}

#[test]
fn audio_ending_early_is_reported() {
    let offset_us = 23 * ACCESS_UNIT_US - 1_000_000;
    let issue = json!({ "type": "audioEnd", "offsetUs": offset_us, "limitUs": FRAME_US });
    assert_eq!(audio_run(aac_stream(0, 23)), issue);
}

#[test]
fn audio_gap_is_reported() {
    let audio: Vec<i64> = (0_i64..47)
        .filter(|&index| index != 20)
        .map(|index| index * ACCESS_UNIT_US)
        .collect();
    let gap_at = 20 * ACCESS_UNIT_US;
    let issue = json!({ "type": "audioGap", "atUs": gap_at, "gapUs": ACCESS_UNIT_US });
    assert_eq!(audio_run(audio), issue);
}

#[test]
fn duplicate_audio_timestamp_is_reported() {
    let mut audio = aac_stream(0, 47);
    audio[2] = audio[1];
    assert_eq!(
        audio_run(audio),
        json!({ "type": "audioOrder", "atUs": ACCESS_UNIT_US })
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
fn software_main10_uses_p010_and_does_not_switch_to_media3_for_unsupported_overlays() {
    let mut request = json!({
        "op": "renderRoute",
        "project": {
            "renderer": "software",
            "activeSequenceId": "main",
            "sequences": [{"id": "main", "tracks": [{"clips": [{"mediaId": "camera"}]}]}],
            "media": [{"id": "camera", "colour": {"standard": "BT2020", "transfer": "HLG"}}]
        },
        "hdr": true,
        "audioOnly": false,
        "software": false,
        "encoders": [{"name": "hardware", "formats": [21, 54]}]
    });
    let plan = call(request.clone()).unwrap();
    assert_eq!(plan["video"]["format"], 54);
    assert_eq!(plan["video"]["transfer"], 7);
    request["project"]["sequences"][0]["tracks"][0]["clips"]
        .as_array_mut()
        .unwrap()
        .push(json!({"kind": "caption"}));
    let with_text = call(request).unwrap();
    assert!(with_text["video"].is_null());
    assert_eq!(with_text["unavailable"], true);
    assert!(with_text["compatibility"].is_null());
}

#[test]
fn hdr_tags_cannot_pass_an_eight_bit_output_as_main10() {
    let mut expected = expectation(10);
    expected["hdr"] = json!(true);
    expected["mime"] = json!("video/hevc");
    let mut found = timeline();
    found["mime"] = json!("video/hevc");
    found["colour"] = json!({"standard": "BT2020", "transfer": "PQ"});
    found["bitDepth"] = call(json!({
        "op": "videoDepth", "mime": "video/hevc", "profile": 1, "config": []
    }))
    .unwrap();
    assert_eq!(
        run(expected, found, ten_frames(), Vec::new()),
        json!({"type": "encoding", "expected": 10, "found": 8})
    );
}
