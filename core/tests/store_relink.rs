use framewell_core::model::Media;
use framewell_core::store::relink::matches;
use serde::Deserialize;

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

fn offline_clip() -> Media {
    Media {
        name: "clip.mov".into(),
        size_bytes: 1_000,
        modified_ms: 42,
        edge_hash: "abc".into(),
        ..Media::default()
    }
}

#[test]
fn file_with_the_same_name_size_time_and_edge_hash_relinks() {
    assert!(matches(&offline_clip(), "clip.mov", 1_000, 42, "abc"));
}

#[test]
fn file_with_a_different_edge_hash_stays_offline() {
    assert!(!matches(&offline_clip(), "clip.mov", 1_000, 42, "xyz"));
}

#[test]
fn shared_identity_fixture_gives_the_same_answers_as_kotlin() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/relink_identity.json"
    );
    let text = std::fs::read_to_string(path).expect("relink fixture reads");
    let fixture: RelinkFixture = serde_json::from_str(&text).expect("relink fixture parses");
    assert!(!fixture.cases.is_empty());
    for case in fixture.cases {
        let media = Media {
            name: case.media.name,
            size_bytes: case.media.size_bytes,
            modified_ms: case.media.modified_ms,
            edge_hash: case.media.edge_hash,
            ..Media::default()
        };
        let candidate = case.candidate;
        let relinks = matches(
            &media,
            &candidate.name,
            candidate.size_bytes,
            candidate.modified_ms,
            &candidate.edge_hash,
        );
        assert_eq!(relinks, case.relinks, "{}", case.name);
    }
}
