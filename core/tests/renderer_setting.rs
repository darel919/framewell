use framewell_core::edit::{Command, History, ProjectEdit, Scope, apply};
use framewell_core::model::{NewVisualClipSize, Project, Renderer};
use framewell_core::render::renderer::effective;
use framewell_core::render::software::plan::needs;
use serde_json::{Value, json};

const SECOND: i64 = 1_000_000;

fn layered_project() -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [
            {"id": "a", "uri": "a.mp4", "kind": "video", "width": 4, "height": 4},
            {"id": "b", "uri": "b.mp4", "kind": "video", "width": 4, "height": 4}
        ],
        "sequences": [{
            "id": "seq",
            "name": "Main",
            "width": 4,
            "height": 4,
            "tracks": [
                {"id": "v1", "kind": "video", "clips": [{
                    "id": "under", "mediaId": "a", "startUs": 0,
                    "durationUs": SECOND, "sourceInUs": 0
                }]},
                {"id": "v2", "kind": "video", "clips": [{
                    "id": "over", "mediaId": "b", "startUs": 0,
                    "durationUs": SECOND, "sourceInUs": SECOND / 4
                }]}
            ]
        }]
    }))
    .expect("project fixture")
}

#[test]
fn auto_is_left_out_of_the_file_and_a_chosen_renderer_is_stored() {
    let mut project = Project::default();
    let auto = serde_json::to_value(&project).expect("project encodes");
    assert!(auto.get("renderer").is_none());

    project.renderer = Renderer::Software;
    let software = serde_json::to_value(&project).expect("project encodes");
    assert_eq!(software["renderer"], json!("software"));
}

#[test]
fn a_project_without_the_key_opens_on_auto() {
    let project: Project = serde_json::from_value(json!({"name": "Older"})).expect("project");
    assert_eq!(project.renderer, Renderer::Auto);
}

#[test]
fn the_renderer_edit_is_undone_with_the_project_scope() {
    let mut project = Project::default();
    let before = project.clone();
    let edit = ProjectEdit::SetRenderer {
        renderer: Renderer::Software,
    };
    apply(&mut project, Command::Project(edit)).expect("software is available");
    assert_eq!(project.renderer, Renderer::Software);

    let mut history = History::new(10);
    history.record(Scope::Project, before);
    let step = history
        .prepare_undo(&project, &project.active_sequence_id)
        .expect("undo prepares")
        .expect("one step to undo");
    assert_eq!(history.commit(step).renderer, Renderer::Auto);
}

#[test]
fn the_new_visual_clip_size_setting_is_restored_by_undo_and_redo() {
    let mut project = Project::default();
    let mut history = History::new(10);
    let before = project.clone();
    let command = Command::Project(ProjectEdit::SetNewVisualClipSize {
        size: Some(NewVisualClipSize::BlurredBackground),
    });
    history.record(
        command.undo_scope().expect("project setting is undoable"),
        before,
    );
    apply(&mut project, command).expect("setting applies");
    assert_eq!(
        project.new_visual_clip_size,
        Some(NewVisualClipSize::BlurredBackground)
    );

    let undo = history
        .prepare_undo(&project, &project.active_sequence_id)
        .expect("undo prepares")
        .expect("setting can be undone");
    project = history.commit(undo);
    assert_eq!(project.new_visual_clip_size, None);

    let redo = history
        .prepare_redo(&project, &project.active_sequence_id)
        .expect("redo prepares")
        .expect("setting can be redone");
    project = history.commit(redo);
    assert_eq!(
        project.new_visual_clip_size,
        Some(NewVisualClipSize::BlurredBackground)
    );
}

#[test]
fn a_renderer_that_cannot_run_is_refused_and_the_project_keeps_its_value() {
    let mut project = Project::default();
    let edit = ProjectEdit::SetRenderer {
        renderer: Renderer::Vulkan,
    };
    let error = apply(&mut project, Command::Project(edit)).expect_err("vulkan is refused");
    assert!(error.to_string().contains("cannot run"));
    assert_eq!(project.renderer, Renderer::Auto);
}

#[test]
fn auto_requires_a_passing_probe_and_explicit_vulkan_reports_why() {
    let auto: Value = serde_json::to_value(effective(Renderer::Auto)).expect("encodes");
    assert_eq!(auto, json!({"renderer": "software", "reason": null}));

    let vulkan: Value = serde_json::to_value(effective(Renderer::Vulkan)).expect("encodes");
    assert_eq!(
        vulkan,
        json!({"renderer": "vulkan", "reason": "probeFailed"})
    );
}

#[test]
fn software_preview_asks_for_each_layer_at_its_own_source_time() {
    let project = layered_project();
    let found = needs(&project, SECOND / 2, (4, 4)).expect("needs resolve");
    let described: Vec<Value> = found
        .iter()
        .map(|need| serde_json::to_value(need).expect("need encodes"))
        .collect();
    assert_eq!(
        described,
        vec![
            json!({"mediaId": "a", "location": "a.mp4", "sourceUs": 500_000, "width": 4, "height": 4, "still": false}),
            json!({"mediaId": "b", "location": "b.mp4", "sourceUs": 750_000, "width": 4, "height": 4, "still": false}),
        ]
    );
}

#[test]
fn explicit_gl_keeps_layer_order_and_source_times_until_the_end_boundary() {
    use framewell_core::model::{ClipKind, Generator};
    use framewell_core::render::gles::{Input, PreviewRequest, frame_plan};

    let mut request = PreviewRequest {
        project: Box::new(layered_project()),
        force_full_effects: false,
    };
    assert!(!request.supported());
    request.project.renderer = Renderer::OpenGlEs;
    let tracks = &mut request.project.sequences[0].tracks;
    let mut third = tracks[1].clone();
    third.id = "v3".into();
    third.clips[0].id = "bars".into();
    third.clips[0].kind = ClipKind::Generator;
    third.clips[0].media_id = None;
    third.clips[0].generator = Some(Generator::default());
    tracks.push(third);
    assert!(request.supported());

    let plan = |time| frame_plan(&request.project, time, (4, 4), false, true).unwrap();
    let middle = plan(SECOND / 2);
    assert_eq!(middle.layers.len(), 3);
    assert!(matches!(middle.layers[2].input, Input::Generator(_)));
    let sources: Vec<_> = middle
        .sources()
        .map(|need| (need.media_id.as_str(), need.source_us))
        .collect();
    assert_eq!(sources, [("a", 500_000), ("b", 750_000)]);
    assert!(plan(SECOND).layers.is_empty());
}
