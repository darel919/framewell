use super::measurement::measure;
use super::plan::prepare;
use super::replay::frame_rgb;
use super::signal::{Depth, Signal};
use super::tap::Tap;
use super::tests_replay::{
    Patch, SECOND, SIZE, WHITE, base_clip, bins, graded, project, sdr_master, title_clip,
};
use super::wire::{RouteRequest, route};
use crate::compositor::Frame;
use crate::model::{ColourIntent, ColourTransfer, Project, Us};
use crate::monitor::{Display, Event, HdrTransfer, Monitor, SdrViewing};
use crate::render::fault::{Intent, Session};
use crate::render::frame_evidence::{
    FaultStatus, FrameEvidence, FrameFacts, lut_contents, plan_hash, source_ids,
};
use crate::render::software::plan::needs;
use crate::render::software::program_words::{pack_rgb10, program_words};
use crate::render::software::{render_delivery_observed, render_frame_at};
use serde_json::{Value, json};

fn external_display() -> Display {
    Display {
        id: 3,
        name: "Living room TV".into(),
        valid: true,
        presentation: true,
        width: 1920,
        height: 1080,
        refresh_millihz: 59_940,
        rotation: 0,
        hdr_types: vec![],
        modes: vec![],
    }
}

fn attach_external_output(monitor: &mut Monitor, scene_key: &str) {
    monitor.apply(Event::Discover {
        host: 1,
        active: true,
        displays: vec![external_display()],
        reported_displays: vec![external_display()],
        connection_changed: None,
    });
    monitor.apply(Event::Program {
        key: Some(scene_key.into()),
        picture: None,
        master: crate::monitor::Master::Sdr,
        signal: crate::monitor::Signal::Sdr8,
        hdr_route: false,
        rate: None,
        source: crate::monitor::MonitorSource::Gpu,
        identity: None,
    });
}

fn program_readings(project: &Project, time_us: Us) -> (String, Vec<[f32; 3]>, Vec<u32>) {
    let prepared = prepare(project, Tap::Program, None, time_us).expect("program request");
    let identity = prepared.identity.key();
    let frame = render_frame_at(project, prepared.time_us, SIZE, &Patch).expect("program renders");
    let histogram = bins(&frame).histogram;
    (identity, frame_rgb(&frame), histogram)
}

fn monitor_state(monitor: &Monitor) -> (SdrViewing, bool, bool, bool) {
    let snapshot = monitor.snapshot();
    (
        snapshot.requested_viewing,
        snapshot.blackout,
        snapshot.pattern,
        snapshot.matching,
    )
}

fn pq_program(mut project: Project) -> Project {
    project.sequences[0].colour_policy.intent = ColourIntent::Pq;
    project
}

fn attach_pq_output(monitor: &mut Monitor, scene_key: &str) -> i32 {
    monitor.apply(Event::Discover {
        host: 1,
        active: true,
        displays: vec![Display {
            hdr_types: vec![2],
            ..external_display()
        }],
        reported_displays: vec![Display {
            hdr_types: vec![2],
            ..external_display()
        }],
        connection_changed: None,
    });
    monitor
        .apply(Event::Program {
            key: Some(scene_key.into()),
            picture: None,
            master: crate::monitor::Master::Pq,
            signal: crate::monitor::Signal::Pq10,
            hdr_route: true,
            rate: None,
            source: crate::monitor::MonitorSource::Gpu,
            identity: None,
        })
        .hdr_request
}

fn delivery_frame(project: &Project, time_us: Us) -> Frame {
    let mut session = Session::new(Intent::Interactive);
    render_delivery_observed(
        project,
        time_us,
        SIZE,
        &Patch,
        &mut session,
        ColourTransfer::Pq,
    )
    .expect("PQ program renders")
}

fn words_of(frame: &Frame) -> Vec<i32> {
    frame_rgb(frame)
        .into_iter()
        .map(|rgb| pack_rgb10(rgb) as i32)
        .collect()
}

fn unpack_codes(words: &[i32]) -> Vec<[f32; 3]> {
    words
        .iter()
        .map(|&word| [0u32, 10, 20].map(|shift| ((word as u32 >> shift) & 1023) as f32 / 1023.0))
        .collect()
}

#[test]
fn external_output_and_program_scopes_read_identical_master_codes() {
    let time = SECOND / 4;
    let scene = pq_program(project(graded(base_clip()), title_clip(WHITE)));
    let local = delivery_frame(&scene, time);
    let local_bins = bins(&local).histogram;
    let mut monitor = Monitor::new(false);
    let requested = attach_pq_output(&mut monitor, "scene");
    assert_eq!(requested, HdrTransfer::Pq as i32);
    let external = program_words(&scene, time, SIZE, &Patch, ColourTransfer::Pq)
        .expect("external program words");
    assert_eq!(external, words_of(&local));
    let external_bins = measure(
        SIZE.0,
        SIZE.1,
        Signal::Pq,
        Depth::Ten,
        &unpack_codes(&external),
    )
    .expect("external codes measure")
    .histogram;
    assert_eq!(external_bins, local_bins);
    monitor.apply(Event::Off { off: true });
    assert_eq!(frame_rgb(&delivery_frame(&scene, time)), frame_rgb(&local));
}

#[test]
fn toggling_the_monitor_controls_leaves_program_bins_unchanged() {
    let time = SECOND / 4;
    let scene = project(graded(base_clip()), title_clip(WHITE));
    let baseline = program_readings(&scene, time);
    let mut monitor = Monitor::new(false);
    attach_external_output(&mut monitor, "scene");
    let toggles = [
        Event::Viewing {
            viewing: SdrViewing::Srgb,
        },
        Event::Blackout { enabled: true },
        Event::Pattern { enabled: true },
        Event::Matching { enabled: true },
        Event::Viewing {
            viewing: SdrViewing::Reference,
        },
    ];
    for toggle in toggles {
        let before = monitor_state(&monitor);
        monitor.apply(toggle);
        assert_ne!(monitor_state(&monitor), before);
        assert_eq!(program_readings(&scene, time), baseline);
    }
}

#[test]
fn the_simulation_tap_is_labelled_approximate_and_separates_its_warnings() {
    let scene = sdr_master(project(base_clip(), title_clip(WHITE)));
    let request: RouteRequest = serde_json::from_value(json!({
        "project": serde_json::to_value(&scene).expect("project json"),
        "tap": "simulation",
        "timeUs": SECOND / 4,
    }))
    .expect("route request");
    let value: Value = route(request).expect("route reply");
    assert_eq!(value["status"], "analyze");
    assert_eq!(value["approximate"], true);
    assert_eq!(
        value["warnings"],
        json!(["outputClipping", "mappedHighlight"])
    );
}

#[test]
fn program_and_source_taps_are_not_approximate_and_warn_about_their_own_stage() {
    let scene = sdr_master(project(base_clip(), title_clip(WHITE)));
    let reply = |tap: &str| -> Value {
        let parsed: RouteRequest = serde_json::from_value(json!({
            "project": serde_json::to_value(&scene).expect("project json"),
            "tap": tap,
            "clipId": "patch-clip",
            "timeUs": SECOND / 4,
        }))
        .expect("route request");
        route(parsed).expect("route reply")
    };
    let program = reply("program");
    assert_eq!(program["approximate"], false);
    assert_eq!(program["warnings"], json!(["outputClipping"]));
    let source = reply("source");
    assert_eq!(source["warnings"], json!(["inputExcursion"]));
}

#[test]
fn an_sdr_program_preview_matches_delivery_before_encoder_quantization() {
    let time = SECOND / 4;
    let scene = sdr_master(project(graded(base_clip()), title_clip(WHITE)));
    let preview = render_frame_at(&scene, time, SIZE, &Patch).expect("Rec.709 preview");
    let mut export = Session::new(Intent::Export);
    let delivery =
        render_delivery_observed(&scene, time, SIZE, &Patch, &mut export, ColourTransfer::Sdr)
            .expect("Rec.709 delivery");
    assert_eq!(frame_rgb(&preview), frame_rgb(&delivery));
    assert!(export.ledger().substitutions().is_empty());
}

#[test]
fn export_and_scope_frames_build_the_same_evidence_for_one_frame() {
    let time = SECOND / 4;
    let scene = sdr_master(project(graded(base_clip()), title_clip(WHITE)));
    let scope = prepare(&scene, Tap::Program, None, time)
        .expect("program prepare")
        .evidence;
    let export = FrameEvidence::describe(
        &scene,
        FrameFacts {
            time_us: time,
            dimensions: SIZE,
            sampled_extent: None,
            plan_hash: plan_hash(&scene, &lut_contents(&scene).expect("lut digest"))
                .expect("plan hash"),
            source_ids: source_ids(&needs(&scene, time, SIZE).expect("needs")),
            proxy_ids: Vec::new(),
            signal: None,
            precision: None,
            fault: FaultStatus::Clear,
        },
    )
    .expect("export evidence");
    assert_eq!(export.plan_hash, scope.plan_hash);
    assert_eq!(export.source_ids, scope.source_ids);
    assert_eq!(export.stages, scope.stages);
    assert_eq!(export.frame_index, scope.frame_index);
    assert_eq!(export.sequence_revision, scope.sequence_revision);
}
