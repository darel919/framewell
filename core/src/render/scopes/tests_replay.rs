use super::gate::{Verdict, judge};
use super::measurement::{Measurement, measure};
use super::plan::{Prepared, prepare};
use super::replay::frame_rgb;
use super::signal::{Depth, Signal};
use super::tap::Tap;
use super::wire::{RouteRequest, route};
use crate::compositor::Frame;
use crate::model::{
    Clip, ClipKind, ColorGrade, ColourIntent, ColourTransfer, GradeMask, Media, MediaKind, Project,
    Renderer, Sequence, TextStyle, Track, TrackKind, Transition, TransitionKind, Us,
};
use crate::monitor::{Display, Event, HdrTransfer, Monitor, SdrViewing};
use crate::render::Lut3d;
use crate::render::fault::{Intent, Session};
use crate::render::frame_evidence::{
    FaultStatus, FrameEvidence, FrameFacts, lut_contents, plan_hash, source_ids,
};
use crate::render::software::plan::needs;
use crate::render::software::program_words::{pack_rgb10, program_words};
use crate::render::software::{FrameSource, render_delivery_observed, render_frame_at};
use serde_json::{Value, json};

const SIZE: (usize, usize) = (8, 8);
const SECOND: Us = 1_000_000;
const PATCH_CODE: f32 = 0.580_689;
const WHITE: u32 = 0xFFFF_FFFF;
const RED: u32 = 0xFFFF_0000;

struct Patch;

impl FrameSource for Patch {
    fn frame(&self, media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        if media.id != "patch" {
            return Err(format!("no source for {}", media.id));
        }
        Ok(Frame::from_fn(SIZE.0, SIZE.1, |_, _| {
            [PATCH_CODE, PATCH_CODE, PATCH_CODE, 1.0]
        }))
    }

    fn text(
        &self,
        style: &TextStyle,
        size: (usize, usize),
        _scale: f32,
    ) -> Result<Option<Frame>, String> {
        let argb = style.color_argb;
        let channel = |shift: u32| ((argb >> shift) & 0xFF) as f32 / 255.0;
        let pixel = [channel(16), channel(8), channel(0), channel(24)];
        Ok(Some(Frame::from_fn(size.0, size.1, |_, _| pixel)))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT for {path}"))
    }
}

fn base_clip() -> Clip {
    Clip {
        id: "patch-clip".into(),
        kind: ClipKind::Media,
        media_id: Some("patch".into()),
        duration_us: 2 * SECOND,
        ..Clip::default()
    }
}

fn graded(mut clip: Clip) -> Clip {
    clip.color = ColorGrade {
        gain: [0.5; 3],
        ..ColorGrade::default()
    };
    clip
}

fn title_clip(argb: u32) -> Clip {
    Clip {
        id: "title".into(),
        kind: ClipKind::Title,
        duration_us: 2 * SECOND,
        transition_in: Some(Transition {
            kind: TransitionKind::CrossDissolve,
            duration_us: SECOND / 2,
            ..Transition::default()
        }),
        text: Some(TextStyle {
            content: "T".into(),
            size: 24.0,
            color_argb: argb,
            background_argb: 0,
            bold: false,
            x: 0.5,
            y: 0.5,
        }),
        ..Clip::default()
    }
}

fn project(base: Clip, title: Clip) -> Project {
    Project {
        media: vec![Media {
            id: "patch".into(),
            kind: MediaKind::Video,
            ..Media::default()
        }],
        active_sequence_id: "seq".into(),
        sequences: vec![Sequence {
            id: "seq".into(),
            width: SIZE.0 as u32,
            height: SIZE.1 as u32,
            tracks: vec![
                Track {
                    id: "v1".into(),
                    kind: TrackKind::Video,
                    clips: vec![base],
                    ..Track::default()
                },
                Track {
                    id: "v2".into(),
                    kind: TrackKind::Video,
                    clips: vec![title],
                    ..Track::default()
                },
            ],
            ..Sequence::default()
        }],
        ..Project::default()
    }
}

fn sdr_master(mut project: Project) -> Project {
    project.sequences[0].colour_policy.intent = ColourIntent::Rec709;
    project
}

fn bins(frame: &Frame) -> Measurement {
    measure(
        frame.width(),
        frame.height(),
        Signal::Pq,
        Depth::Ten,
        &frame_rgb(frame),
    )
    .expect("frame measures")
}

fn program(project: &Project, time_us: Us) -> Measurement {
    let frame = render_frame_at(project, time_us, SIZE, &Patch).expect("program renders");
    bins(&frame)
}

fn clip_only(project: &Project, time_us: Us) -> Measurement {
    let prepared = prepare(project, Tap::Clip, Some("patch-clip"), time_us).expect("clip");
    let frame = render_frame_at(&prepared.project, time_us, SIZE, &Patch).expect("clip renders");
    bins(&frame)
}

#[test]
fn clip_scope_ignores_other_tracks_while_program_sees_every_stage() {
    let mid_dissolve = SECOND / 4;
    let baseline = project(base_clip(), title_clip(WHITE));
    let retitled = project(base_clip(), title_clip(RED));
    let regraded = project(graded(base_clip()), title_clip(WHITE));

    assert_eq!(
        clip_only(&baseline, mid_dissolve).histogram,
        clip_only(&retitled, mid_dissolve).histogram
    );
    assert_ne!(
        program(&baseline, mid_dissolve).histogram,
        program(&retitled, mid_dissolve).histogram
    );
    assert_ne!(
        clip_only(&baseline, mid_dissolve).histogram,
        clip_only(&regraded, mid_dissolve).histogram
    );
    assert_ne!(
        program(&baseline, mid_dissolve).histogram,
        program(&regraded, mid_dissolve).histogram
    );
}

#[test]
fn a_half_width_mask_and_a_dissolve_change_program_only_where_they_apply() {
    let mid_dissolve = SECOND / 4;
    let after_dissolve = SECOND;
    let baseline = project(graded(base_clip()), title_clip(WHITE));
    let masked_base = Clip {
        mask: Some(GradeMask {
            width: 0.5,
            ..GradeMask::default()
        }),
        ..graded(base_clip())
    };
    let masked = project(masked_base, title_clip(WHITE));
    let undissolved = project(
        graded(base_clip()),
        Clip {
            transition_in: None,
            ..title_clip(WHITE)
        },
    );

    assert_ne!(
        program(&baseline, mid_dissolve).histogram,
        program(&masked, mid_dissolve).histogram
    );
    assert_ne!(
        program(&baseline, mid_dissolve).histogram,
        program(&undissolved, mid_dissolve).histogram
    );
    assert_eq!(
        program(&baseline, after_dissolve).histogram,
        program(&undissolved, after_dissolve).histogram
    );
}

#[test]
fn source_request_is_unchanged_by_grade_and_title_edits() {
    let time = SECOND / 4;
    let baseline = project(base_clip(), title_clip(WHITE));
    let edited = project(graded(base_clip()), title_clip(RED));
    let before: Prepared<'_> =
        prepare(&baseline, Tap::Source, Some("patch-clip"), time).expect("source request");
    let after: Prepared<'_> =
        prepare(&edited, Tap::Source, Some("patch-clip"), time).expect("source request");
    assert_eq!(before.needs, after.needs);
    assert_eq!(before.route, after.route);
}

#[test]
fn renderer_choice_does_not_change_program_bins() {
    let time = SECOND / 4;
    let automatic = project(base_clip(), title_clip(WHITE));
    let mut software = project(base_clip(), title_clip(WHITE));
    software.renderer = Renderer::Software;
    assert_eq!(
        program(&automatic, time).histogram,
        program(&software, time).histogram
    );
}

#[test]
fn a_response_computed_before_a_seek_is_late() {
    let scene = project(base_clip(), title_clip(WHITE));
    let earlier = prepare(&scene, Tap::Clip, Some("patch-clip"), SECOND / 4)
        .expect("earlier")
        .identity
        .key();
    let current = prepare(&scene, Tap::Clip, Some("patch-clip"), SECOND / 2)
        .expect("current")
        .identity
        .key();
    assert_eq!(judge(&current, &earlier), Verdict::Late);
    assert_eq!(judge(&current, &current), Verdict::Current);
}

#[test]
fn route_decides_in_rust_that_an_earlier_response_is_late() {
    let scene = project(base_clip(), title_clip(WHITE));
    let earlier = prepare(&scene, Tap::Clip, Some("patch-clip"), SECOND / 4)
        .expect("earlier")
        .identity
        .key();
    let request: RouteRequest = serde_json::from_value(json!({
        "project": serde_json::to_value(&scene).expect("project json"),
        "tap": "clip",
        "clipId": "patch-clip",
        "timeUs": SECOND / 2,
        "cadence": "playback",
        "responseIdentity": earlier,
    }))
    .expect("route request");
    let value: Value = route(request).expect("route reply");
    assert_eq!(value["verdict"], "late");
}

fn external_display() -> Display {
    Display {
        id: 3,
        name: "Living room TV".into(),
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
        another_display_reported: true,
        connection_changed: None,
    });
    monitor.apply(Event::Program {
        key: Some(scene_key.into()),
        picture: None,
        master: crate::monitor::Master::Sdr,
        signal: crate::monitor::Signal::Sdr8,
        hdr_route: false,
        rate: None,
        gpu_draw: true,
        identity: None,
    });
}

fn program_readings(project: &Project, time_us: Us) -> (String, Vec<[f32; 3]>, Vec<u32>) {
    let identity = prepare(project, Tap::Program, None, time_us)
        .expect("program request")
        .identity
        .key();
    let frame = render_frame_at(project, time_us, SIZE, &Patch).expect("program renders");
    let histogram = bins(&frame).histogram;
    (identity, frame_rgb(&frame), histogram)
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
        another_display_reported: true,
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
            gpu_draw: true,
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
        monitor.apply(toggle);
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
