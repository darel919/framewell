use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use framewell_core::archive::{
    Entry, EntryKind, Extracted, Limits, allow_entry, encode, planned_sources, rebase, verify,
};
use framewell_core::model::{Clip, Media, Project, Track};
use framewell_core::store::ProjectStore;

fn entry(path: &str, kind: EntryKind, source: Option<&str>) -> Entry {
    Entry {
        path: path.into(),
        kind,
        source: source.map(str::to_owned),
        size_bytes: 2,
        sha256: "ab".into(),
    }
}

fn copied(path: &str, sha256: &str) -> BTreeMap<String, Extracted> {
    BTreeMap::from([(
        path.to_owned(),
        Extracted {
            size_bytes: 2,
            sha256: sha256.into(),
        },
    )])
}

#[test]
fn names_outside_the_archive_namespace_are_refused() {
    let limits = Limits::default();
    let names = [
        "../escape.json",
        "/etc/escape.json",
        "media\\..\\escape.mov",
        "media/../escape.mov",
    ];
    for name in names {
        let refused = allow_entry(&limits, name, &[], 0).expect_err(name);
        assert_eq!(refused.code(), "unsafeEntry");
    }
    assert!(allow_entry(&limits, "media/0.mp4", &[], 0).is_ok());
}

#[test]
fn a_manifest_must_match_what_was_extracted_and_not_be_newer() {
    let text = encode(vec![entry("project.json", EntryKind::Project, None)]).expect("encodes");
    assert!(verify(Some(&text), &copied("project.json", "AB")).is_ok());
    let mismatch = verify(Some(&text), &copied("project.json", "cd")).expect_err("digest");
    assert_eq!(mismatch.code(), "hashMismatch");
    let newer = text.replace("\"archiveVersion\":1", "\"archiveVersion\":2");
    let refused = verify(Some(&newer), &copied("project.json", "ab")).expect_err("newer");
    assert_eq!(refused.code(), "newerVersion");
}

#[test]
fn an_imported_project_points_at_its_extracted_files() {
    let directory: PathBuf =
        std::env::temp_dir().join(format!("framewell-archive-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    let mut project = Project::default();
    project.media.push(Media {
        id: "media-1".into(),
        uri: "content://media/1".into(),
        name: "Take.MP4".into(),
        ..Media::default()
    });
    project.sequences[0].tracks.push(Track {
        id: "track-v1".into(),
        locked: true,
        clips: vec![Clip {
            id: "clip-1".into(),
            media_id: Some("media-1".into()),
            duration_us: 1_000_000,
            lut_path: Some("/old/look.cube".into()),
            ..Clip::default()
        }],
        ..Track::default()
    });
    ProjectStore::create(&directory, &project).expect("project is stored");

    let sources = planned_sources(&directory).expect("sources are planned");
    let entries: Vec<Entry> = sources
        .iter()
        .map(|source| entry(&source.path, source.kind, Some(&source.source)))
        .collect();
    let videos = rebase(&directory, "file:///imported/", &entries).expect("rebases");

    assert_eq!(videos[0].uri, "file:///imported/media/0.mp4");
    let (_, stored, _) = ProjectStore::open(&directory).expect("reopens");
    let clip = &stored.sequences[0].tracks[0].clips[0];
    let expected = directory.join("luts/0.cube").to_string_lossy().into_owned();
    assert_eq!(clip.lut_path.as_deref(), Some(expected.as_str()));
    let _ = fs::remove_dir_all(&directory);
}
