use framewell_core::model::{
    Clip, ColourStandard, ColourTags, ColourTransfer, FIRST_SEQUENCE_ID, Media, Project, Sequence,
    Track, Transition, TransitionKind,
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

fn pq_media(id: &str, duration_us: i64) -> Media {
    Media {
        colour: Some(ColourTags {
            standard: ColourStandard::Bt2020,
            transfer: ColourTransfer::Pq,
        }),
        ..media(id, duration_us)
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

fn hold_of(project: &Project, exporting: bool) -> Value {
    let reply = call(json!({
        "op": "dissolveTail",
        "project": project,
        "trackId": "v1",
        "windowStartUs": 0,
        "windowEndUs": 4 * SECOND_US,
        "exporting": exporting,
    }))
    .expect("dissolve tail request succeeds");
    reply
        .as_array()
        .expect("pieces are an array")
        .iter()
        .find(|piece| piece["kind"] == json!("hold"))
        .expect("a hold piece")
        .clone()
}

#[test]
fn an_sdr_hold_redecodes_the_last_source_frame_at_the_transition() {
    let project = project(2 * SECOND_US, Some(SECOND_US / 2));
    let hold = hold_of(&project, true);
    assert_eq!(hold["precision"], json!("sdr8"));
    assert_eq!(hold["media3Carries"], json!(false));
    assert_eq!(hold["block"], json!("frameUnavailable"));
    assert_eq!(hold["startUs"], json!(2 * SECOND_US));
    assert_eq!(hold["endUs"], json!(2 * SECOND_US + SECOND_US / 2));
    assert_eq!(hold["sourceUs"], json!(2 * SECOND_US - 1));
    assert!(
        hold["name"]
            .as_str()
            .is_some_and(|name| name.starts_with("held-"))
    );
}

#[test]
fn an_hdr_hold_stays_native_but_media3_cannot_carry_its_precision() {
    let mut project = project(2 * SECOND_US, Some(SECOND_US / 2));
    project.media[0] = pq_media("a", 2 * SECOND_US);
    for exporting in [true, false] {
        let hold = hold_of(&project, exporting);
        assert_eq!(
            hold["block"],
            if exporting {
                json!("hdrPrecision")
            } else {
                Value::Null
            }
        );
        assert_eq!(
            hold["precision"],
            if exporting {
                json!("pq")
            } else {
                json!("sdr8")
            }
        );
        assert_eq!(hold["sourcePrecision"], json!("pq"));
        assert_eq!(hold["approximate"], json!(!exporting));
        assert_eq!(hold["media3Carries"], json!(false));
        assert_eq!(hold["startUs"], json!(2 * SECOND_US));
        assert_eq!(hold["sourceUs"], json!(2 * SECOND_US - 1));
    }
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
