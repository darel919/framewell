use framewell_core::color::master::Master;
use framewell_core::compositor::{Domain, Frame, Layer, Output, compose};
use framewell_core::interaction::call;
use framewell_core::model::{
    Clip, ClipKind, ColorGrade, ColourIntent, DEFAULT_GRAPHICS_WHITE_NITS, GradeDomain, Keyframe,
    LutColourSpace, LutKind, Project, SourceProfile, Track, TrackKind, Transform,
};
use framewell_core::render::grain::GrainAtlas;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn clip(id: &str, kind: ClipKind) -> Clip {
    Clip {
        id: id.into(),
        kind,
        duration_us: 4_000_000,
        ..Clip::default()
    }
}

fn track(id: &str, locked: bool, clips: Vec<Clip>) -> Track {
    Track {
        id: id.into(),
        kind: TrackKind::Video,
        locked,
        clips,
        ..Track::default()
    }
}

fn document(tracks: Vec<Track>) -> Value {
    let mut project = Project::default();
    project.sequences[0].tracks = tracks;
    serde_json::to_value(project).expect("project serializes")
}

fn paste(doc: &Value, selected: &[&str], source: &Clip, groups: Value) -> Value {
    paste_from(doc, selected, source, false, groups)
}

fn paste_from(
    doc: &Value,
    selected: &[&str],
    source: &Clip,
    legacy_grade_domain: bool,
    groups: Value,
) -> Value {
    call(json!({
        "op": "pasteAttributes",
        "project": doc,
        "selectedIds": selected,
        "linked": false,
        "source": {"clip": source, "legacyGradeDomain": legacy_grade_domain},
        "groups": groups,
    }))
    .expect("paste request succeeds")
}

fn edit_for<'a>(edits: &'a Value, op: &str, clip_id: &str) -> Option<&'a Value> {
    edits.as_array()?.iter().find(|edit| {
        edit["op"] == op && (edit["clipId"] == clip_id || edit["clip"]["id"] == clip_id)
    })
}

#[test]
fn pastes_chosen_groups_and_speed_only_onto_matching_clips() {
    let source = Clip {
        id: "source".into(),
        kind: ClipKind::Media,
        speed: 2.0,
        transform: Transform {
            x: 0.25,
            ..Transform::default()
        },
        color: ColorGrade {
            saturation: 0.5,
            ..ColorGrade::default()
        },
        keyframes: BTreeMap::from([(
            "x".to_string(),
            vec![Keyframe {
                value: 0.5,
                ..Keyframe::default()
            }],
        )]),
        ..Clip::default()
    };
    let doc = document(vec![track(
        "video",
        false,
        vec![clip("dst", ClipKind::Media), clip("title", ClipKind::Title)],
    )]);

    let groups = call(json!({ "op": "attributeGroups", "source": source }))
        .expect("groups request succeeds");
    assert!(groups.as_array().expect("groups").contains(&json!("Speed")));
    let title_groups = call(json!({
        "op": "attributeGroups",
        "source": clip("title", ClipKind::Title),
    }))
    .expect("groups request succeeds");
    assert!(
        !title_groups
            .as_array()
            .expect("groups")
            .contains(&json!("Speed"))
    );

    let edits = paste(
        &doc,
        &["dst", "title"],
        &source,
        json!(["Motion", "Color", "Speed"]),
    );

    let dst = edit_for(&edits, "updateClip", "dst").expect("dst updated");
    assert_eq!(dst["clip"]["transform"]["x"], 0.25);
    assert_eq!(dst["clip"]["color"]["saturation"], 0.5);
    assert_eq!(dst["clip"]["keyframes"]["x"][0]["value"], 0.5);
    let dst_speed = edit_for(&edits, "setSpeed", "dst").expect("dst speed set");
    assert_eq!(dst_speed["speed"], 2.0);
    let title = edit_for(&edits, "updateClip", "title").expect("title updated");
    assert_eq!(title["clip"]["color"]["saturation"], 0.5);
    assert!(edit_for(&edits, "setSpeed", "title").is_none());
}

#[test]
fn locked_track_clips_are_never_paste_targets() {
    let doc = document(vec![track(
        "video",
        true,
        vec![clip("locked", ClipKind::Media)],
    )]);
    let source = Clip {
        id: "source".into(),
        transform: Transform {
            x: 0.25,
            ..Transform::default()
        },
        ..Clip::default()
    };

    let edits = paste(&doc, &["locked"], &source, json!(["Motion"]));

    assert_eq!(edits, json!([]));
}

#[test]
fn constant_speed_paste_skips_keyed_sources_and_targets() {
    let mut ramp = clip("ramp", ClipKind::Media);
    ramp.speed_keys.push(Keyframe {
        value: 0.5,
        ..Keyframe::default()
    });
    let mut fast = clip("fast", ClipKind::Media);
    fast.speed = 2.0;
    let doc = document(vec![track("v", false, vec![ramp.clone(), fast.clone()])]);
    assert_eq!(paste(&doc, &["ramp"], &fast, json!(["Speed"])), json!([]));
    assert_eq!(paste(&doc, &["fast"], &ramp, json!(["Speed"])), json!([]));
}

#[test]
fn a_grade_and_lut_pasted_from_another_sequence_keep_their_authored_domain() {
    let mut project = Project::default();
    project.sequences[0].colour_policy.intent = ColourIntent::Pq;
    let mut sdr = project.sequences[0].clone();
    sdr.id = "sequence-sdr".into();
    sdr.colour_policy.intent = ColourIntent::Rec709;
    sdr.tracks = vec![track("video", false, vec![clip("dst", ClipKind::Media)])];
    project.sequences.push(sdr);
    project.active_sequence_id = "sequence-sdr".into();
    let source = Clip {
        id: "source".into(),
        kind: ClipKind::Media,
        lut_path: Some("look.cube".into()),
        lut_colour_space: LutColourSpace::Pq,
        color: ColorGrade {
            saturation: 0.5,
            ..ColorGrade::default()
        },
        ..Clip::default()
    };
    let doc = serde_json::to_value(&project).expect("project serializes");
    let edits = paste(&doc, &["dst"], &source, json!(["Color", "Lut"]));
    let updated = edit_for(&edits, "updateClip", "dst").expect("dst updated");
    let pasted: Clip =
        serde_json::from_value(updated["clip"].clone()).expect("pasted clip deserializes");
    assert_eq!(pasted.lut_colour_space, LutColourSpace::Pq);
    assert_eq!(pasted.lut_path.as_deref(), Some("look.cube"));
    assert_eq!(pasted.color.saturation, 0.5);
    assert_eq!(
        project
            .sequence("sequence-sdr")
            .map(|s| s.colour_policy.intent),
        Some(ColourIntent::Rec709)
    );
}

#[test]
fn a_managed_grade_pasted_between_sequences_keeps_its_authored_domain() {
    let mut project = Project::default();
    project.sequences[0].id = "pq-sequence".into();
    project.sequences[0].colour_policy.intent = ColourIntent::Pq;
    let mut sdr = project.sequences[0].clone();
    sdr.id = "sdr-sequence".into();
    sdr.colour_policy.intent = ColourIntent::Rec709;
    sdr.tracks = vec![track("video", false, vec![clip("dst", ClipKind::Media)])];
    project.sequences.push(sdr);
    project.active_sequence_id = "sdr-sequence".into();
    let source = Clip {
        id: "source".into(),
        kind: ClipKind::Media,
        grade_domain: Some(GradeDomain::Managed),
        color: ColorGrade {
            saturation: 0.5,
            ..ColorGrade::default()
        },
        ..Clip::default()
    };
    let doc = serde_json::to_value(&project).expect("project serializes");
    let edits = paste(&doc, &["dst"], &source, json!(["Color"]));
    let updated = edit_for(&edits, "updateClip", "dst").expect("dst updated");
    let pasted: Clip =
        serde_json::from_value(updated["clip"].clone()).expect("pasted clip deserializes");
    assert_eq!(pasted.grade_domain, Some(GradeDomain::Managed));
    assert_eq!(pasted.color.saturation, 0.5);
}

#[test]
fn a_grade_copied_from_a_legacy_sequence_keeps_its_domain_and_leaves_unselected_clips_alone() {
    let source = Clip {
        id: "source".into(),
        kind: ClipKind::Media,
        color: ColorGrade {
            saturation: 0.5,
            ..ColorGrade::default()
        },
        ..Clip::default()
    };
    let doc = document(vec![track(
        "video",
        false,
        vec![clip("dst", ClipKind::Media), clip("other", ClipKind::Media)],
    )]);
    let edits = paste_from(&doc, &["dst"], &source, true, json!(["Color"]));
    let updated = edit_for(&edits, "updateClip", "dst").expect("dst updated");
    let pasted: Clip =
        serde_json::from_value(updated["clip"].clone()).expect("pasted clip deserializes");
    assert_eq!(pasted.grade_domain, Some(GradeDomain::Legacy));
    assert_eq!(pasted.color.saturation, 0.5);
    assert!(edit_for(&edits, "updateClip", "other").is_none());
}

fn pq_peak_render(atlas: &GrainAtlas, clip: &Clip) -> f32 {
    let source = Frame::new(1, 1, vec![[1.0; 4]]).expect("non-empty frame");
    let layers = [Layer {
        source: &source,
        clip,
        lut: None,
        transition: None,
    }];
    let output = Output {
        width: 1,
        height: 1,
        time_us: 0,
        domain: Domain::Mastered(Master::Pq),
        graphics_white_nits: DEFAULT_GRAPHICS_WHITE_NITS,
    };
    compose(&layers, output, atlas).pixel(0, 0)[0]
}

#[test]
fn m11_a_grade_pasted_from_an_sdr_sequence_renders_in_its_authored_domain_in_a_pq_sequence() {
    let shared = Clip {
        id: "shared".into(),
        kind: ClipKind::Media,
        source_profile: SourceProfile::Pq,
        color: ColorGrade {
            saturation: 0.5,
            ..ColorGrade::default()
        },
        ..Clip::default()
    };
    let destination = Clip {
        source_profile: SourceProfile::Pq,
        ..clip("dst", ClipKind::Media)
    };
    let mut project = Project::default();
    project.sequences[0].colour_policy.intent = ColourIntent::Pq;
    project.sequences[0].tracks = vec![track("video", false, vec![destination])];
    let doc = serde_json::to_value(&project).expect("project serializes");
    let edits = paste_from(&doc, &["dst"], &shared, true, json!(["Color"]));
    let updated = edit_for(&edits, "updateClip", "dst").expect("dst updated");
    let pasted: Clip =
        serde_json::from_value(updated["clip"].clone()).expect("pasted clip deserializes");
    assert_eq!(pasted.grade_domain, Some(GradeDomain::Legacy));

    let atlas = GrainAtlas::generate();
    let managed = Clip {
        grade_domain: None,
        ..pasted.clone()
    };
    let legacy_pixel = pq_peak_render(&atlas, &pasted);
    let managed_pixel = pq_peak_render(&atlas, &managed);
    assert!(managed_pixel > 1.0);
    assert!(legacy_pixel > 0.19 && legacy_pixel <= 0.203 + 1e-4);
}

#[test]
fn a_look_paste_never_moves_or_overwrites_an_input_conversion_lut() {
    let mut input = clip("input", ClipKind::Media);
    input.lut_path = Some("input.cube".into());
    input.lut_kind = LutKind::Conversion;
    let doc = document(vec![track("video", false, vec![input])]);
    let grade = Clip {
        id: "grade".into(),
        kind: ClipKind::Media,
        lut_path: Some("look.cube".into()),
        color: ColorGrade {
            saturation: 0.5,
            ..ColorGrade::default()
        },
        ..Clip::default()
    };
    let edits = paste(&doc, &["input"], &grade, json!(["Color", "Lut"]));
    let updated = edit_for(&edits, "updateClip", "input").expect("the colour grade still pastes");
    let pasted: Clip =
        serde_json::from_value(updated["clip"].clone()).expect("pasted clip deserializes");
    assert_eq!(pasted.lut_path.as_deref(), Some("input.cube"));
    assert_eq!(pasted.lut_kind, LutKind::Conversion);
    assert_eq!(pasted.color.saturation, 0.5);

    let mut look = clip("look", ClipKind::Media);
    look.lut_kind = LutKind::Look;
    let doc = document(vec![track("video", false, vec![look])]);
    let conversion = Clip {
        id: "conversion".into(),
        kind: ClipKind::Media,
        lut_path: Some("input.cube".into()),
        lut_kind: LutKind::Conversion,
        ..Clip::default()
    };
    assert_eq!(
        paste(&doc, &["look"], &conversion, json!(["Lut"])),
        json!([])
    );
}
