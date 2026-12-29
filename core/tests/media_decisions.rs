use framewell_core::media::call;
use framewell_core::media::proxy::manifest::{self, VERSION};
use framewell_core::media::proxy::parity::{self, Query as ParityQuery, Segment};
use framewell_core::media::proxy::report::FileReport;
use framewell_core::media::proxy::status::{self, ProxyStatus};
use framewell_core::media::proxy::verdict::{self, Cause, Query as VerdictQuery, Verdict};
use framewell_core::media::proxy::{identity, layout, queue, segments};
use framewell_core::media::source::reachability::{self, Probe};
use framewell_core::media::source::relink::{self, Candidate, Query};
use framewell_core::model::{ColourTags, Media};
use serde::Deserialize;
use serde_json::{Value, json};

#[test]
fn a_clip_is_planned_in_ten_second_segments_with_a_short_tail() {
    let plan = segments::plan(25_000_000).expect("a 25 second clip plans");
    let ends: Vec<i64> = plan.iter().map(|segment| segment.end_us).collect();
    assert_eq!(ends, [10_000_000, 20_000_000, 25_000_000]);
    assert_eq!(plan[2].index, 2);
    assert_eq!(plan[2].start_us, 20_000_000);
}

#[test]
fn a_re_added_job_moves_to_the_back_of_the_queue() {
    let text = queue::add("", job("a")).expect("first add encodes");
    let text = queue::add(&text, job("b")).expect("second add encodes");
    let text = queue::add(&text, job("a")).expect("re-add encodes");
    let head = queue::head(&text).map(|job| job.media_id);
    assert_eq!(head, Some("b".to_owned()));
}

#[test]
fn an_unreadable_queue_file_is_treated_as_empty() {
    assert!(queue::head("not json").is_none());
    let text = queue::remove("not json", "a").expect("remove encodes");
    assert_eq!(text, "[]");
}

#[test]
fn clearing_a_checkpoint_keeps_the_finished_proxy_and_its_manifest() {
    assert_eq!(layout::segment_name(3), "segment-0003.mp4");
    let names = [
        "segment-0000.mp4",
        layout::NAMES.output,
        layout::NAMES.manifest,
        layout::NAMES.identity,
        layout::NAMES.candidate,
        "segment-0000.mp4.route",
        "manifest.json.previous",
        "proxy.mp4.previous",
        "proxy.mp4.publishing",
    ]
    .map(str::to_owned)
    .to_vec();
    let mut stale = layout::stale_names(names);
    stale.sort();
    let mut expected = [
        "identity.key".to_owned(),
        "proxy.candidate.mp4".to_owned(),
        "segment-0000.mp4".to_owned(),
        "segment-0000.mp4.route".to_owned(),
    ];
    expected.sort();
    assert_eq!(stale, expected);
}

#[test]
fn only_sources_that_did_not_answer_are_offline() {
    let probes = vec![
        Probe {
            key: "a".into(),
            online: true,
        },
        Probe {
            key: "b".into(),
            online: false,
        },
    ];
    assert_eq!(reachability::offline_keys(probes), ["b"]);
}

fn stored() -> Media {
    Media {
        name: "clip.mov".into(),
        size_bytes: 1_000,
        modified_ms: 42,
        edge_hash: "abc".into(),
        ..Media::default()
    }
}

fn source(is_virtual: bool) -> Candidate {
    Candidate {
        name: "clip.mov".into(),
        size_bytes: 1_000,
        modified_ms: 42,
        is_virtual,
    }
}

fn query(found: Candidate, content_hash: Option<&str>) -> Query {
    Query {
        media: Box::new(stored()),
        candidate: found,
        content_hash: content_hash.map(str::to_owned),
    }
}

#[test]
fn a_matching_source_relinks_only_with_its_content_hash() {
    assert!(relink::needs_content_hash(&query(source(false), None)));
    assert!(relink::matches(&query(source(false), Some("abc"))));
    assert!(!relink::matches(&query(source(false), Some("xyz"))));
    assert!(!relink::matches(&query(source(false), None)));
}

#[test]
fn a_virtual_document_never_relinks() {
    assert!(!relink::needs_content_hash(&query(source(true), None)));
    assert!(!relink::matches(&query(source(true), Some("abc"))));
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Identity {
    name: String,
    size_bytes: u64,
    modified_ms: i64,
    edge_hash: String,
}

#[derive(Deserialize)]
struct RelinkCase {
    name: String,
    media: Identity,
    candidate: Identity,
    relinks: bool,
}

#[derive(Deserialize)]
struct RelinkFixture {
    cases: Vec<RelinkCase>,
}

#[test]
fn shared_identity_fixture_gives_the_same_answers_through_the_media_decision() {
    let text = include_str!("fixtures/relink_identity.json");
    let fixture: RelinkFixture = serde_json::from_str(text).expect("relink fixture parses");
    assert!(!fixture.cases.is_empty());
    for case in fixture.cases {
        let probe = Query {
            media: Box::new(Media {
                name: case.media.name,
                size_bytes: case.media.size_bytes,
                modified_ms: case.media.modified_ms,
                edge_hash: case.media.edge_hash,
                ..Media::default()
            }),
            candidate: Candidate {
                name: case.candidate.name,
                size_bytes: i64::try_from(case.candidate.size_bytes).expect("fixture size fits"),
                modified_ms: case.candidate.modified_ms,
                is_virtual: false,
            },
            content_hash: None,
        };
        let content_hash = relink::needs_content_hash(&probe).then_some(case.candidate.edge_hash);
        let query = Query {
            content_hash,
            ..probe
        };
        assert_eq!(relink::matches(&query), case.relinks, "{}", case.name);
    }
}

fn job(media_id: &str) -> queue::Job {
    queue::Job {
        media_id: media_id.into(),
        name: format!("{media_id}.mov"),
        source_uri: format!("content://{media_id}"),
        project_dir: "/projects/one".into(),
        duration_us: 25_000_000,
        source_height: 2160,
        selected_video_track_index: 0,
        first_video_track_index: 0,
        attempts: 0,
        frame_rate: None,
        source_fingerprint: "edge-1".into(),
        source_colour: None,
    }
}

const FINGERPRINT: &str = "edge-1";
const FILE_BYTES: u64 = 4_096;
const SDR_TRANSFER: i64 = 3;
const PQ_TRANSFER: i64 = 6;
const BT709: i64 = 1;
const BT2020: i64 = 6;
const LIMITED: i64 = 2;
const FULL: i64 = 1;

fn probe_json(transfer: Option<i64>, standard: Option<i64>, range: Option<i64>) -> Value {
    json!({
        "kind": "video",
        "durationUs": 10_000_000,
        "width": 1280,
        "height": 720,
        "hasAudio": true,
        "audioMime": "audio/mp4a-latm",
        "frameRate": { "num": 30, "den": 1 },
        "video": {
            "mime": "video/avc",
            "profile": 8,
            "colourStandard": standard,
            "colourTransfer": transfer,
            "colourRange": range,
            "colourMatrix": BT709,
            "colourConflict": false,
            "bitstreamComplete": true,
            "rotation": 0,
            "firstUs": 0,
        },
    })
}

fn report(transfer: Option<i64>, standard: Option<i64>, range: Option<i64>) -> FileReport {
    serde_json::from_value(probe_json(transfer, standard, range)).expect("probe parses")
}

fn report_with_matrix(matrix: Option<i64>) -> FileReport {
    let mut probe = probe_json(Some(SDR_TRANSFER), Some(BT709), Some(LIMITED));
    probe["video"]["colourMatrix"] = matrix.map_or(Value::Null, |value| json!(value));
    serde_json::from_value(probe).expect("probe with matrix parses")
}

fn sdr_file() -> FileReport {
    report(Some(SDR_TRANSFER), Some(BT709), Some(LIMITED))
}

fn colour(standard: &str, transfer: &str) -> Option<ColourTags> {
    serde_json::from_value(json!({ "standard": standard, "transfer": transfer })).ok()
}

fn sdr_source() -> Option<ColourTags> {
    colour("BT709", "SDR")
}

fn hdr_source() -> Option<ColourTags> {
    colour("BT2020", "PQ")
}

fn recorded(report: &FileReport, fingerprint: &str, source: Option<ColourTags>) -> Value {
    let manifest = manifest::record(report, FILE_BYTES, fingerprint, source).expect("sdr records");
    serde_json::to_value(manifest).expect("manifest serializes")
}

fn judge(file: FileReport, source: Option<ColourTags>, manifest: Option<Value>) -> Verdict {
    verdict::judge(&VerdictQuery {
        probe: Some(Box::new(file)),
        file_bytes: FILE_BYTES,
        fingerprint: FINGERPRINT.into(),
        source,
        manifest: manifest.map(|value| value.to_string()),
    })
}

#[test]
fn a_verified_sdr_proxy_with_a_current_manifest_is_reused() {
    let manifest = recorded(&sdr_file(), FINGERPRINT, hdr_source());
    let verdict = judge(sdr_file(), hdr_source(), Some(manifest));
    assert_eq!(verdict, Verdict::Reuse);
}

#[test]
fn a_proxy_manifest_requires_bt709_matrix_evidence() {
    let manifest = recorded(&report_with_matrix(Some(BT709)), FINGERPRINT, sdr_source());
    assert_eq!(manifest["signal"]["matrix"], json!(BT709));
    assert_eq!(
        judge(
            report_with_matrix(Some(BT709)),
            sdr_source(),
            Some(manifest.clone())
        ),
        Verdict::Reuse
    );
    assert_eq!(
        judge(
            report_with_matrix(Some(BT2020)),
            sdr_source(),
            Some(manifest)
        ),
        Verdict::Regenerate {
            cause: Cause::Unverified
        }
    );
}

#[test]
fn an_untagged_proxy_is_never_trusted_as_sdr() {
    let untagged = report(None, None, None);
    assert_eq!(
        judge(untagged, sdr_source(), None),
        Verdict::Regenerate {
            cause: Cause::Untagged
        }
    );
}

#[test]
fn an_hdr_coded_proxy_is_regenerated_even_for_an_sdr_source() {
    let pq = report(Some(PQ_TRANSFER), Some(BT2020), Some(LIMITED));
    assert_eq!(
        judge(pq, sdr_source(), None),
        Verdict::Regenerate {
            cause: Cause::HdrCoded
        }
    );
}

#[test]
fn an_sdr_looking_proxy_of_an_hdr_source_is_not_assumed_tone_mapped() {
    assert_eq!(
        judge(sdr_file(), hdr_source(), None),
        Verdict::Regenerate {
            cause: Cause::BakedUnknown
        }
    );
}

#[test]
fn an_offline_proxy_without_its_own_sdr_tags_is_never_read_as_sdr() {
    let hdr_coded = report(Some(PQ_TRANSFER), Some(BT2020), Some(LIMITED));
    assert_eq!(
        judge(hdr_coded, None, None),
        Verdict::Regenerate {
            cause: Cause::HdrCoded
        }
    );
    assert_eq!(
        judge(report(None, None, None), None, None),
        Verdict::Regenerate {
            cause: Cause::Untagged
        }
    );
    assert_eq!(
        judge(sdr_file(), hdr_source(), None),
        Verdict::Regenerate {
            cause: Cause::BakedUnknown
        }
    );
}

#[test]
fn an_offline_sdr_proxy_without_known_provenance_is_regenerated() {
    let verdict = judge(sdr_file(), None, None);
    assert_eq!(
        verdict,
        Verdict::Regenerate {
            cause: Cause::BakedUnknown
        }
    );
    assert_eq!(
        status::of_media(true, Some(&verdict)),
        Some(ProxyStatus::NeedsRegenerate {
            cause: Cause::BakedUnknown
        })
    );
}

#[test]
fn a_manifest_bit_depth_the_file_no_longer_has_is_a_changed_file() {
    let mut recorded_manifest = recorded(&sdr_file(), FINGERPRINT, sdr_source());
    recorded_manifest["bitDepth"] = json!(10);
    assert_eq!(
        judge(sdr_file(), sdr_source(), Some(recorded_manifest)),
        Verdict::Regenerate {
            cause: Cause::FileChanged
        }
    );
}

#[test]
fn an_offline_media_with_a_regenerating_proxy_reports_needs_regenerate() {
    let verdict = judge(report(None, None, None), None, None);
    assert_eq!(
        status::of_media(true, Some(&verdict)),
        Some(ProxyStatus::NeedsRegenerate {
            cause: Cause::Untagged
        })
    );
}

#[test]
fn an_offline_media_with_an_unusable_proxy_never_reports_usable() {
    let hdr_coded = judge(
        report(Some(PQ_TRANSFER), Some(BT2020), Some(LIMITED)),
        None,
        None,
    );
    assert_ne!(
        status::of_media(true, Some(&hdr_coded)),
        Some(ProxyStatus::Usable)
    );
    assert_ne!(status::of_media(true, None), Some(ProxyStatus::Usable));
    assert_eq!(status::of_media(false, Some(&hdr_coded)), None);
}

#[test]
fn full_range_or_unknown_transfer_is_not_sdr() {
    let full = report(Some(SDR_TRANSFER), Some(BT709), Some(FULL));
    let hlg_bt709 = report(Some(7), Some(BT709), Some(LIMITED));
    assert_eq!(
        judge(full, sdr_source(), None),
        Verdict::Regenerate {
            cause: Cause::UnknownSignal
        }
    );
    assert_eq!(
        judge(hlg_bt709, sdr_source(), None),
        Verdict::Regenerate {
            cause: Cause::UnknownSignal
        }
    );
}

#[test]
fn a_manifest_stops_applying_when_its_source_file_or_provenance_changes() {
    let other_source = recorded(&sdr_file(), "edge-2", sdr_source());
    assert_eq!(
        judge(sdr_file(), sdr_source(), Some(other_source)),
        Verdict::Regenerate {
            cause: Cause::SourceChanged
        }
    );
    let sdr_recorded = recorded(&sdr_file(), FINGERPRINT, sdr_source());
    assert_eq!(
        judge(sdr_file(), hdr_source(), Some(sdr_recorded.clone())),
        Verdict::Regenerate {
            cause: Cause::IdentityChanged
        }
    );
    let replaced = verdict::judge(&VerdictQuery {
        probe: Some(Box::new(sdr_file())),
        file_bytes: FILE_BYTES + 1,
        fingerprint: FINGERPRINT.into(),
        source: sdr_source(),
        manifest: Some(sdr_recorded.to_string()),
    });
    assert_eq!(
        replaced,
        Verdict::Regenerate {
            cause: Cause::FileChanged
        }
    );
}

#[test]
fn a_proxy_manifest_from_an_unsupported_format_or_without_a_version_is_not_trusted() {
    let mut newer = recorded(&sdr_file(), FINGERPRINT, sdr_source());
    newer["version"] = json!(VERSION + 1);
    assert_eq!(
        judge(sdr_file(), sdr_source(), Some(newer)),
        Verdict::Regenerate {
            cause: Cause::UnsupportedVersion
        }
    );
    let mut older = recorded(&sdr_file(), FINGERPRINT, sdr_source());
    older["version"] = json!(VERSION - 1);
    assert_eq!(
        judge(sdr_file(), sdr_source(), Some(older)),
        Verdict::Regenerate {
            cause: Cause::UnsupportedVersion
        }
    );
    assert_eq!(
        judge(
            sdr_file(),
            sdr_source(),
            Some(json!({ "mime": "video/avc" }))
        ),
        Verdict::Regenerate {
            cause: Cause::Unreadable
        }
    );
}

#[test]
fn a_missing_video_track_is_regenerated() {
    let verdict = verdict::judge(&VerdictQuery {
        probe: None,
        file_bytes: FILE_BYTES,
        fingerprint: FINGERPRINT.into(),
        source: sdr_source(),
        manifest: None,
    });
    assert_eq!(
        verdict,
        Verdict::Regenerate {
            cause: Cause::NoVideo
        }
    );
}

#[test]
fn a_verdict_without_a_manifest_requests_proxy_regeneration() {
    let request = json!({
        "op": "proxyJudge",
        "probe": probe_json(Some(SDR_TRANSFER), Some(BT709), Some(LIMITED)),
        "fileBytes": FILE_BYTES,
        "fingerprint": FINGERPRINT,
        "source": { "standard": "BT709", "transfer": "SDR" },
        "manifest": null,
    });
    let response = call(request).expect("judge answers");
    assert_eq!(response["action"], json!("regenerate"));
    assert_eq!(response["cause"], json!("bakedUnknown"));
}

#[test]
fn a_media3_segment_with_another_colour_matrix_is_reported_for_rebuild() {
    let mut bt2020 = sdr_probe();
    bt2020["video"]["colourMatrix"] = json!(BT2020);
    let mut bt709 = sdr_probe();
    bt709["video"]["colourMatrix"] = json!(BT709);
    let issues = mismatches(vec![
        segment(0, "native", bt709),
        segment(1, "media3", bt2020),
    ]);
    let fields: Vec<(usize, &str)> = issues
        .iter()
        .map(|issue| (issue.index, issue.field))
        .collect();
    assert_eq!(fields, [(1, "matrix")]);
}

fn segment(index: usize, route: &str, probe: Value) -> Segment {
    serde_json::from_value(json!({
        "index": index,
        "lengthUs": 10_000_000,
        "route": route,
        "probe": probe,
    }))
    .expect("segment parses")
}

fn mismatches(segments: Vec<Segment>) -> Vec<parity::Mismatch> {
    parity::check(&ParityQuery { segments })
}

fn sdr_probe() -> Value {
    probe_json(Some(SDR_TRANSFER), Some(BT709), Some(LIMITED))
}

#[test]
fn native_and_media3_segments_with_the_same_sdr_facts_pass_parity() {
    let segments = vec![
        segment(0, "native", sdr_probe()),
        segment(1, "media3", sdr_probe()),
        segment(2, "native", sdr_probe()),
    ];
    assert!(mismatches(segments).is_empty());
}

#[test]
fn a_media3_segment_with_another_range_or_no_tags_is_reported_for_rebuild() {
    let full = probe_json(Some(SDR_TRANSFER), Some(BT709), Some(FULL));
    let untagged = probe_json(None, None, None);
    let issues = mismatches(vec![
        segment(0, "native", sdr_probe()),
        segment(1, "media3", full),
        segment(2, "media3", untagged),
    ]);
    let fields: Vec<(usize, &str, &str)> = issues
        .iter()
        .map(|issue| (issue.index, issue.route.as_str(), issue.field))
        .collect();
    assert_eq!(fields, [(1, "media3", "signal"), (2, "media3", "signal")]);
}

#[test]
fn parity_reports_size_length_depth_and_missing_reads() {
    let mut tall = sdr_probe();
    tall["width"] = json!(1920);
    let mut ten_bit = sdr_probe();
    ten_bit["video"]["profile"] = json!(16);
    let mut short = sdr_probe();
    short["durationUs"] = json!(9_000_000);
    let segments = vec![
        segment(0, "native", sdr_probe()),
        segment(1, "media3", tall),
        segment(2, "media3", short),
        segment(3, "media3", ten_bit),
        Segment {
            index: 4,
            length_us: 10_000_000,
            route: "native".into(),
            probe: None,
        },
    ];
    let fields: Vec<&str> = mismatches(segments)
        .iter()
        .map(|found| found.field)
        .collect();
    assert_eq!(
        fields,
        ["dimensions", "duration", "bitDepth", "profile", "readable"]
    );
}

#[test]
fn a_segment_with_another_rotation_is_reported_for_rebuild() {
    let mut rotated = sdr_probe();
    rotated["video"]["rotation"] = json!(90);
    let issues = mismatches(vec![
        segment(0, "native", sdr_probe()),
        segment(1, "media3", rotated),
    ]);
    let fields: Vec<(usize, &str)> = issues
        .iter()
        .map(|issue| (issue.index, issue.field))
        .collect();
    assert_eq!(fields, [(1, "rotation")]);
}

#[test]
fn segment_parity_rejects_missing_or_different_frame_rate_evidence() {
    let mut unmeasured = sdr_probe();
    unmeasured["frameRate"] = Value::Null;
    let mut different = sdr_probe();
    different["frameRate"] = json!({ "num": 24, "den": 1 });
    let issues = mismatches(vec![
        segment(0, "native", sdr_probe()),
        segment(1, "media3", unmeasured),
        segment(2, "native", different),
    ]);
    let fields: Vec<(usize, &str)> = issues
        .iter()
        .map(|issue| (issue.index, issue.field))
        .collect();
    assert_eq!(fields, [(1, "frameRate"), (2, "frameRate")]);
}

#[test]
fn a_segment_that_does_not_start_within_one_frame_of_its_join_is_reported() {
    let mut late = sdr_probe();
    late["video"]["firstUs"] = json!(400_000);
    let mut slightly = sdr_probe();
    slightly["video"]["firstUs"] = json!(20_000);
    let mut unmeasured = sdr_probe();
    unmeasured["video"]["firstUs"] = Value::Null;
    let issues = mismatches(vec![
        segment(0, "native", sdr_probe()),
        segment(1, "media3", late),
        segment(2, "media3", slightly),
        segment(3, "media3", unmeasured),
    ]);
    let fields: Vec<(usize, &str)> = issues
        .iter()
        .map(|issue| (issue.index, issue.field))
        .collect();
    assert_eq!(fields, [(1, "firstPts"), (3, "firstPts")]);
}

#[test]
fn segment_parity_rejects_incomplete_depth_and_matrix_evidence() {
    let mut incomplete = sdr_probe();
    incomplete["video"]["bitstreamComplete"] = json!(false);
    let mut unknown_depth = sdr_probe();
    unknown_depth["video"]["profile"] = Value::Null;
    let mut unknown_matrix = sdr_probe();
    unknown_matrix["video"]["colourMatrix"] = Value::Null;
    let mut contradictory = sdr_probe();
    contradictory["video"]["colourConflict"] = json!(true);
    let fields: Vec<(usize, &str)> = mismatches(vec![
        segment(0, "native", sdr_probe()),
        segment(1, "media3", incomplete),
        segment(2, "media3", unknown_depth),
        segment(3, "media3", unknown_matrix),
        segment(4, "native", contradictory),
    ])
    .iter()
    .map(|issue| (issue.index, issue.field))
    .collect();
    assert_eq!(
        fields,
        [
            (1, "bitstream"),
            (2, "bitDepth"),
            (3, "matrix"),
            (4, "signalConflict")
        ]
    );
}

#[test]
fn a_proxy_without_bt709_matrix_evidence_cannot_be_recorded() {
    let result = manifest::record(
        &report_with_matrix(None),
        FILE_BYTES,
        FINGERPRINT,
        sdr_source(),
    );
    assert!(result.is_err());
}

#[test]
fn a_proxy_whose_bitstream_contradicts_its_tags_is_regenerated_as_contradictory() {
    let mut probe = sdr_probe();
    probe["video"]["colourConflict"] = json!(true);
    let file = serde_json::from_value::<FileReport>(probe).expect("probe parses");
    assert_eq!(
        judge(file, sdr_source(), None),
        Verdict::Regenerate {
            cause: Cause::Contradictory
        }
    );
}

#[test]
fn an_sdr_proxy_without_complete_bitstream_evidence_is_not_verified() {
    let mut probe = sdr_probe();
    probe["video"]["bitstreamComplete"] = json!(false);
    let file = serde_json::from_value::<FileReport>(probe).expect("probe parses");
    assert_eq!(
        judge(file, sdr_source(), None),
        Verdict::Regenerate {
            cause: Cause::Unverified
        }
    );
}

#[test]
fn a_joined_proxy_is_recorded_only_when_it_is_sdr_and_as_long_as_planned() {
    let built = manifest::build(&manifest::Query {
        probe: Some(Box::new(sdr_file())),
        file_bytes: FILE_BYTES,
        fingerprint: FINGERPRINT.into(),
        source: hdr_source(),
        expected_duration_us: Some(10_100_000),
    })
    .expect("a planned SDR proxy records");
    assert_eq!(built.baked, identity::PQ_TO_SDR);
    assert_eq!(built.bit_depth, Some(8));
    let hlg = manifest::record(
        &sdr_file(),
        FILE_BYTES,
        FINGERPRINT,
        colour("BT2020", "HLG"),
    )
    .expect("a tagged HLG source records its baked transform");
    assert_eq!(hlg.baked, identity::HLG_TO_SDR);

    let too_short = manifest::build(&manifest::Query {
        probe: Some(Box::new(sdr_file())),
        file_bytes: FILE_BYTES,
        fingerprint: FINGERPRINT.into(),
        source: hdr_source(),
        expected_duration_us: Some(30_000_000),
    });
    assert!(too_short.is_err());

    let pq = report(Some(PQ_TRANSFER), Some(BT2020), Some(LIMITED));
    let not_sdr = manifest::build(&manifest::Query {
        probe: Some(Box::new(pq)),
        file_bytes: FILE_BYTES,
        fingerprint: FINGERPRINT.into(),
        source: hdr_source(),
        expected_duration_us: None,
    });
    assert!(not_sdr.is_err());
}

#[test]
fn cache_identity_follows_the_source_and_its_baked_transform() {
    let key = identity::key(FINGERPRINT, sdr_source());
    assert_eq!(key, identity::key(FINGERPRINT, sdr_source()));
    assert_ne!(key, identity::key("edge-2", sdr_source()));
    assert_ne!(key, identity::key(FINGERPRINT, hdr_source()));
    assert_ne!(
        identity::key(FINGERPRINT, hdr_source()),
        identity::key(FINGERPRINT, colour("BT2020", "HLG")),
    );
}

#[test]
fn only_an_online_video_whose_proxy_was_rejected_is_requeued() {
    let request = json!({
        "op": "proxyRequeue",
        "media": [
            { "id": "rejected", "kind": "video", "offline": false },
            { "id": "offline", "kind": "video", "offline": true },
            { "id": "accepted", "kind": "video", "offline": false },
            { "id": "audio", "kind": "audio", "offline": false },
        ],
        "verdicts": {
            "rejected": { "action": "regenerate", "cause": "hdrCoded" },
            "offline": { "action": "regenerate", "cause": "hdrCoded" },
            "accepted": { "action": "reuse" },
            "audio": { "action": "regenerate", "cause": "untagged" },
        },
    });
    assert_eq!(call(request).expect("requeue answers"), json!(["rejected"]));
}
