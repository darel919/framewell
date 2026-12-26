use framewell_core::media::proxy::{layout, queue, segments};
use framewell_core::media::source::reachability::{self, Probe};
use framewell_core::media::source::relink::{self, Candidate, Query};
use framewell_core::model::Media;
use serde::Deserialize;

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
fn clearing_a_checkpoint_keeps_the_finished_proxy() {
    assert_eq!(layout::segment_name(3), "segment-0003.mp4");
    let stale = "segment-0000.mp4";
    let names = vec![stale.to_owned(), layout::NAMES.output.to_owned()];
    assert_eq!(layout::stale_names(names), ["segment-0000.mp4"]);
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
        attempts: 0,
        frame_rate: None,
    }
}
