use framewell_core::model::Media;
use framewell_core::store::relink::matches;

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
