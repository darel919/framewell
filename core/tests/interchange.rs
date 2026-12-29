use framewell_core::interchange::{to_edl, to_fcpxml, to_otio};
use framewell_core::model::{Clip, FIRST_SEQUENCE_ID, Media, Project, Sequence, Track};

#[test]
fn fcpxml_escapes_names_and_writes_spine_with_asset_refs() {
    let project = Project {
        name: "Reel & <Cut>".into(),
        media: vec![Media {
            id: "m1".into(),
            name: "a\"b'c".into(),
            uri: "file:///x?y=1&z=2".into(),
            duration_us: 10_000_000,
            ..Media::default()
        }],
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks: vec![Track {
                clips: vec![Clip {
                    media_id: Some("m1".into()),
                    name: "A&B <x>\u{1}\n".into(),
                    duration_us: 2_000_000,
                    ..Clip::default()
                }],
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        ..Project::default()
    };
    let xml = to_fcpxml(&project, &project.sequences[0]);
    assert!(xml.starts_with("<?xml"));
    assert!(xml.contains("<project name=\"Reel &amp; &lt;Cut&gt;\">"));
    assert!(xml.contains("name=\"a&quot;b&apos;c\""));
    assert!(xml.contains("src=\"file:///x?y=1&amp;z=2\""));
    assert!(xml.contains("<asset-clip ref=\"r2\" name=\"A&amp;B &lt;x&gt;&#10;\""));
    assert!(!xml.contains('\u{1}'));
}

#[test]
fn edl_writes_non_drop_timecode_from_frame_rate() {
    let start_us = 3_723_040_000;
    let project = Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            fps_num: 25,
            fps_den: 1,
            tracks: vec![Track {
                clips: vec![Clip {
                    media_id: Some("m1".into()),
                    name: "take".into(),
                    start_us,
                    source_in_us: start_us,
                    duration_us: 1_000_000,
                    ..Clip::default()
                }],
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        media: vec![Media {
            id: "m1".into(),
            name: "take".into(),
            ..Media::default()
        }],
        ..Project::default()
    };
    let edl = to_edl(&project, &project.sequences[0]);
    assert!(edl.starts_with("TITLE: Untitled\nFCM: NON-DROP FRAME\n"));
    assert!(edl.contains("C        01:02:03:01 01:02:04:01 01:02:03:01 01:02:04:01\n"));
    assert!(edl.contains("* FROM CLIP NAME: take\n"));
}

#[test]
fn otio_places_gaps_before_clips_on_each_track() {
    let project = Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks: vec![Track {
                name: "V1".into(),
                clips: vec![Clip {
                    media_id: Some("m1".into()),
                    start_us: 1_000_000,
                    duration_us: 2_000_000,
                    ..Clip::default()
                }],
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        media: vec![Media {
            id: "m1".into(),
            name: "take".into(),
            uri: "file:///take.mp4".into(),
            duration_us: 10_000_000,
            ..Media::default()
        }],
        ..Project::default()
    };
    let document: serde_json::Value =
        serde_json::from_str(&to_otio(&project, &project.sequences[0])).expect("valid OTIO JSON");
    assert_eq!(document["OTIO_SCHEMA"], "Timeline.1");
    let track = &document["tracks"]["children"][0];
    assert_eq!(track["OTIO_SCHEMA"], "Track.1");
    assert_eq!(track["children"][0]["OTIO_SCHEMA"], "Gap.1");
    assert_eq!(
        track["children"][0]["source_range"]["duration"]["value"],
        30
    );
    let clip = &track["children"][1];
    assert_eq!(clip["OTIO_SCHEMA"], "Clip.1");
    assert_eq!(clip["media_reference"]["target_url"], "file:///take.mp4");
    assert_eq!(clip["source_range"]["duration"]["value"], 60);
}

#[test]
fn fcpxml_maps_the_full_source_span_of_a_retimed_clip() {
    let project = Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks: vec![Track {
                clips: vec![Clip {
                    media_id: Some("m1".into()),
                    duration_us: 5_000_000,
                    source_in_us: 10_000_000,
                    speed: 2.0,
                    ..Clip::default()
                }],
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        media: vec![Media {
            id: "m1".into(),
            duration_us: 30_000_000,
            ..Media::default()
        }],
        ..Project::default()
    };
    let xml = to_fcpxml(&project, &project.sequences[0]);
    assert!(xml.contains("start=\"5s\" duration=\"5s\""), "{xml}");
    assert!(xml.contains("time=\"10s\" value=\"20s\""), "{xml}");
}
