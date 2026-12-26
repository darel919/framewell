use framewell_core::model::{
    Clip, FIRST_SEQUENCE_ID, Media, Project, Sequence, Track, Transition, TransitionKind,
};
use framewell_core::playback::call;
use serde_json::{Value, json};

const SECOND_US: i64 = 1_000_000;

fn media(id: &str, duration_us: i64) -> Media {
    Media {
        id: id.into(),
        uri: format!("content://{id}"),
        duration_us,
        ..Media::default()
    }
}

fn clip(media_id: &str, start_us: i64, dissolve_us: Option<i64>) -> Clip {
    Clip {
        id: format!("{media_id}-{start_us}"),
        media_id: Some(media_id.into()),
        start_us,
        duration_us: 2 * SECOND_US,
        transition_in: dissolve_us.map(|duration_us| Transition {
            kind: TransitionKind::CrossDissolve,
            duration_us,
            ..Transition::default()
        }),
        ..Clip::default()
    }
}

fn project(outgoing_media_us: i64, dissolve_us: Option<i64>) -> Project {
    let clips = vec![clip("a", 0, None), clip("b", 2 * SECOND_US, dissolve_us)];
    Project {
        media: vec![media("a", outgoing_media_us), media("b", 10 * SECOND_US)],
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            tracks: vec![Track {
                id: "v1".into(),
                clips,
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        ..Project::default()
    }
}

fn pieces(project: &Project) -> Vec<Value> {
    let reply = call(json!({
        "op": "dissolveTail",
        "project": project,
        "trackId": "v1",
        "windowStartUs": 0,
        "windowEndUs": 4 * SECOND_US,
    }))
    .expect("dissolve tail request succeeds");
    reply.as_array().expect("pieces are an array").clone()
}

fn needs_layering(project: &Project) -> Value {
    call(json!({ "op": "needsLayering", "project": project })).expect("layering request succeeds")
}

#[test]
fn a_source_with_no_footage_left_holds_its_last_frame_under_the_dissolve() {
    let project = project(2 * SECOND_US, Some(SECOND_US / 2));
    let pieces = pieces(&project);
    assert_eq!(pieces.len(), 3);
    assert_eq!(pieces[0]["kind"], json!("gap"));
    assert_eq!(pieces[1]["kind"], json!("hold"));
    assert_eq!(pieces[1]["startUs"], json!(2 * SECOND_US));
    assert_eq!(pieces[1]["endUs"], json!(2 * SECOND_US + SECOND_US / 2));
    assert_eq!(pieces[1]["sourceUs"], json!(2 * SECOND_US - 1));
    assert_eq!(pieces[2]["endUs"], json!(4 * SECOND_US));
    assert_eq!(needs_layering(&project), json!(true));
}

#[test]
fn a_source_with_handles_keeps_playing_under_the_dissolve() {
    let project = project(10 * SECOND_US, Some(SECOND_US / 2));
    let kinds: Vec<Value> = pieces(&project)
        .iter()
        .map(|piece| piece["kind"].clone())
        .collect();
    assert_eq!(kinds, vec![json!("gap"), json!("clip"), json!("gap")]);
}

#[test]
fn a_cut_has_no_tail_and_needs_no_layering() {
    let project = project(2 * SECOND_US, None);
    assert!(pieces(&project).is_empty());
    assert_eq!(needs_layering(&project), json!(false));
}
