use framewell_core::interaction::call;
use framewell_core::model::{Clip, Media, MediaKind, Project, Track, TrackKind, Us};
use serde_json::{Value, json};

fn media(id: &str, duration_us: Us, has_audio: bool) -> Media {
    Media {
        id: id.into(),
        name: id.into(),
        kind: MediaKind::Video,
        duration_us,
        has_audio,
        ..Media::default()
    }
}

fn clip(id: &str, start_us: Us, duration_us: Us) -> Clip {
    Clip {
        id: id.into(),
        start_us,
        duration_us,
        ..Clip::default()
    }
}

fn track(id: &str, kind: TrackKind, locked: bool, clips: Vec<Clip>) -> Track {
    Track {
        id: id.into(),
        kind,
        locked,
        clips,
        ..Track::default()
    }
}

fn document(tracks: Vec<Track>) -> Value {
    let mut project = Project {
        media: vec![media("source", 6_000_000, true)],
        ..Default::default()
    };
    project.sequences[0].tracks = tracks;
    serde_json::to_value(project).expect("project serializes")
}

fn insert(doc: &Value, selected: &str) -> Value {
    call(json!({
        "op": "insertIntoTimeline",
        "project": doc,
        "mediaId": "source",
        "selectedTrackId": selected,
        "sourceInUs": 0,
        "durationUs": null,
        "linkId": "link-1",
        "newAudioTrackId": "audio-new",
    }))
    .expect("insert request succeeds")
}

#[test]
fn appends_a_linked_pair_after_the_last_clip_and_avoids_busy_audio() {
    let doc = document(vec![
        track(
            "video",
            TrackKind::Video,
            false,
            vec![clip("first", 0, 4_000_000)],
        ),
        track(
            "audio",
            TrackKind::Audio,
            false,
            vec![clip("busy", 3_000_000, 2_000_000)],
        ),
    ]);

    let plan = insert(&doc, "video");

    assert_eq!(plan["status"], "ready");
    assert_eq!(
        plan["newTracks"],
        json!([{ "kind": "audio", "number": 2, "id": "audio-new" }])
    );
    let picture = &plan["commands"][0];
    assert_eq!(picture["op"], "addClip");
    assert_eq!(picture["trackId"], "video");
    assert_eq!(picture["clip"]["startUs"], 4_000_000);
    assert_eq!(picture["clip"]["durationUs"], 6_000_000);
    assert_eq!(picture["clip"]["linkId"], "link-1");
    assert_eq!(picture["clip"]["detachedAudio"], true);
    let sound = &plan["commands"][1];
    assert_eq!(sound["op"], "addClip");
    assert_eq!(sound["trackId"], "audio-new");
    assert_eq!(sound["clip"]["linkId"], "link-1");
    assert_eq!(sound["clip"]["detachedAudio"], false);
}

#[test]
fn refuses_when_the_only_track_of_the_media_kind_is_locked() {
    let doc = document(vec![track("video", TrackKind::Video, true, Vec::new())]);

    let plan = insert(&doc, "video");

    assert_eq!(plan, json!({ "status": "noFreeTrack", "kind": "video" }));
}
