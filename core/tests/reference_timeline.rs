use framewell_core::model::{
    Clip, ClipKind, FIRST_SEQUENCE_ID, Media, MediaKind, Project, Sequence, TextStyle, Track,
    TrackKind,
};
use framewell_core::reference::call;
use serde_json::{Value, json};

fn project_json(tracks: Vec<Track>, media: Vec<Media>) -> Value {
    let project = Project {
        media,
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks,
            ..Sequence::default()
        }],
        ..Project::default()
    };
    serde_json::to_value(project).expect("project serializes")
}

fn clip(id: &str, kind: ClipKind, start_us: i64, duration_us: i64, media_id: Option<&str>) -> Clip {
    Clip {
        id: id.into(),
        kind,
        start_us,
        duration_us,
        media_id: media_id.map(Into::into),
        ..Clip::default()
    }
}

fn media(id: &str, kind: MediaKind) -> Media {
    Media {
        id: id.into(),
        kind,
        uri: format!("file:///{id}.mp4"),
        ..Media::default()
    }
}

fn track(id: &str, kind: TrackKind, clips: Vec<Clip>) -> Track {
    Track {
        id: id.into(),
        kind,
        clips,
        ..Track::default()
    }
}

fn track_list(project: &Value, list: &str) -> Value {
    call(json!({ "op": "trackList", "list": list, "project": project })).expect("list resolves")
}

#[test]
fn track_segments_fill_the_window_and_map_each_clip_by_its_index() {
    let mut title = clip("title", ClipKind::Title, 4_000_000, 1_000_000, None);
    title.text = Some(TextStyle::default());
    let online = clip("online", ClipKind::Media, 1_000_000, 1_000_000, Some("m1"));
    let offline = clip("offline", ClipKind::Media, 3_000_000, 1_000_000, Some("m2"));
    let mut offline_media = media("m2", MediaKind::Video);
    offline_media.offline = true;
    let project = project_json(
        vec![track("v1", TrackKind::Video, vec![title, online, offline])],
        vec![media("m1", MediaKind::Video), offline_media],
    );

    let segments = call(json!({
        "op": "trackSegments",
        "project": project,
        "trackId": "v1",
        "windowStartUs": 0,
        "windowEndUs": 5_000_000,
    }))
    .expect("segments resolve");

    assert_eq!(
        segments,
        json!([
            { "kind": "gap", "startUs": 0, "endUs": 1_000_000, "black": false },
            { "kind": "clip", "startUs": 1_000_000, "endUs": 2_000_000, "clipIndex": 1 },
            { "kind": "gap", "startUs": 2_000_000, "endUs": 3_000_000, "black": false },
            { "kind": "gap", "startUs": 3_000_000, "endUs": 4_000_000, "black": true },
            { "kind": "title", "startUs": 4_000_000, "endUs": 5_000_000, "clipIndex": 0 },
        ]),
    );
}

#[test]
fn unknown_track_is_rejected_with_its_id() {
    let project = project_json(Vec::new(), Vec::new());
    let error = call(json!({
        "op": "trackSegments",
        "project": project,
        "trackId": "missing",
        "windowStartUs": 0,
        "windowEndUs": 1000,
    }))
    .expect_err("unknown track must fail");
    assert!(error.contains("missing"));
}

#[test]
fn picture_and_text_tracks_split_at_the_top_visible_picture_track() {
    let picture = track(
        "v1",
        TrackKind::Video,
        vec![clip("a", ClipKind::Media, 0, 1000, Some("m1"))],
    );
    let text = track(
        "v2",
        TrackKind::Video,
        vec![clip("t", ClipKind::Title, 0, 1000, None)],
    );
    let muted = Track {
        mute: true,
        ..track(
            "v3",
            TrackKind::Video,
            vec![clip("b", ClipKind::Media, 0, 1000, Some("m1"))],
        )
    };
    let project = project_json(
        vec![picture, text, muted],
        vec![media("m1", MediaKind::Video)],
    );

    assert_eq!(track_list(&project, "pictureTracks"), json!([0]));
    assert_eq!(track_list(&project, "textTracks"), json!([1]));
}

#[test]
fn source_selection_and_retime_follow_the_proxy_and_speed_rules() {
    let mut proxied = media("m1", MediaKind::Video);
    proxied.proxy_path = Some("/cache/m1.mp4".into());
    let original = call(json!({
        "op": "sourceSelection",
        "media": proxied,
        "useProxies": false,
    }))
    .expect("selection resolves");
    assert_eq!(
        original,
        json!({ "location": "file:///m1.mp4", "proxy": false })
    );

    let proxy = call(json!({
        "op": "sourceSelection",
        "media": proxied,
        "useProxies": true,
    }))
    .expect("selection resolves");
    assert_eq!(proxy, json!({ "location": "/cache/m1.mp4", "proxy": true }));

    let mut retimed = clip("c", ClipKind::Media, 1000, 1000, Some("m1"));
    retimed.source_in_us = 500;
    retimed.speed = 2.0;
    let source_time = call(json!({
        "op": "sourceTime",
        "clip": retimed,
        "timelineUs": 1500,
    }))
    .expect("source time resolves");
    assert_eq!(source_time, json!(1500));

    retimed.speed = 0.0;
    let clamped = call(json!({ "op": "playbackSpeed", "clip": retimed }))
        .expect("speed resolves")
        .as_f64()
        .expect("speed is a number");
    assert!((clamped - 0.01).abs() < 1e-6);
}
