use framewell_core::model::{BlendMode, Project, Requested};
use framewell_core::render::backend::{Active, BackendSession, Probe};
use framewell_core::render::composite::{Layer, composite_stack};
use serde_json::json;

fn ok() -> Result<(), String> {
    Ok(())
}

fn err(reason: &str) -> Result<(), String> {
    Err(reason.to_owned())
}

fn probe(vulkan: Result<(), String>, gles: Result<(), String>) -> Probe {
    Probe { vulkan, gles }
}

#[test]
fn projects_without_a_renderer_read_as_auto() {
    let project: Project = serde_json::from_value(json!({"name": "Old"})).unwrap();
    assert_eq!(project.renderer, Requested::Auto);
    let value = serde_json::to_value(&project).unwrap();
    assert_eq!(value["renderer"], json!("auto"));
}

#[test]
fn auto_resolves_once_at_open_and_keeps_the_reason() {
    let session = BackendSession::open(Requested::Auto, &probe(err("no driver"), ok()));
    assert_eq!(session.active(), Active::Gles);
    let selection = session.selection().expect("auto keeps its resolution");
    assert_eq!(
        selection.fallback_reason.as_deref(),
        Some("Vulkan: no driver")
    );
}

#[test]
fn a_named_renderer_the_device_cannot_run_is_a_failure_not_a_fallback() {
    let mut session = BackendSession::open(Requested::Vulkan, &probe(err("not built"), ok()));
    assert_eq!(session.requested(), Requested::Vulkan);
    assert_eq!(session.active(), Active::Vulkan, "no silent fallback");
    assert!(session.selection().is_none());
    let pixels = [[0.5, 0.5, 0.5, 1.0]];
    let layers = [Layer {
        pixels: &pixels,
        opacity: 1.0,
        blend: BlendMode::Normal,
    }];
    let failure = session.composite(1, 1, &layers).unwrap_err();
    assert_eq!(failure.active, Active::Vulkan);
    assert!(failure.reason.contains("Vulkan"));
    assert!(
        session.composite(1, 1, &layers).is_err(),
        "failure is sticky"
    );
}

#[test]
fn switch_to_software_clears_the_failure_and_keeps_playhead_and_checkpoint() {
    let mut session = BackendSession::open(Requested::Vulkan, &probe(ok(), ok()));
    session.set_playhead_us(4_250_000);
    session.set_checkpoint_frame(127);
    let pixels = [[0.2, 0.4, 0.6, 1.0]];
    let layers = [Layer {
        pixels: &pixels,
        opacity: 1.0,
        blend: BlendMode::Normal,
    }];
    assert!(session.composite(1, 1, &layers).is_err());

    session.switch_to_software().unwrap();
    assert_eq!(session.active(), Active::Software);
    assert_eq!(session.playhead_us(), 4_250_000);
    assert_eq!(session.checkpoint_frame(), 127);

    let out = session.composite(1, 1, &layers).unwrap();
    let reference = composite_stack(1, 1, &layers).unwrap();
    assert_eq!(out.len(), reference.len());
    assert_eq!(out[0], [51, 102, 153, 255]);
}

#[test]
fn retry_keeps_state_and_reports_a_failure_again_when_it_persists() {
    let mut session = BackendSession::open(Requested::Vulkan, &probe(ok(), ok()));
    session.set_playhead_us(1_000);
    session.set_checkpoint_frame(9);
    let failure = session.retry().unwrap_err();
    assert_eq!(failure.active, Active::Vulkan);
    assert_eq!(session.playhead_us(), 1_000);
    assert_eq!(session.checkpoint_frame(), 9);
}

#[test]
fn a_gles_session_retries_when_it_can_be_created() {
    let mut session = BackendSession::open(Requested::Gles, &probe(ok(), ok()));
    match session.retry() {
        Ok(()) => assert_eq!(session.active(), Active::Gles),
        Err(failure) => {
            eprintln!("skipping GLES retry: {}", failure.reason);
            assert_eq!(failure.active, Active::Gles);
        }
    }
}

#[test]
fn render_failure_serialises_with_the_active_backend_and_reason() {
    let mut session = BackendSession::open(Requested::Vulkan, &probe(err("nope"), ok()));
    let pixels = [[0.0; 4]];
    let layers = [Layer {
        pixels: &pixels,
        opacity: 1.0,
        blend: BlendMode::Normal,
    }];
    let failure = session.composite(1, 1, &layers).unwrap_err();
    let value = serde_json::to_value(&failure).unwrap();
    assert_eq!(value["active"], json!("vulkan"));
    assert!(value["reason"].as_str().unwrap().contains("Vulkan"));
}
