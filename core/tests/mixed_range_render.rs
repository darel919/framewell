use framewell_core::color::hdr::{hlg_display_nits_to_signal, pq_oetf};
use framewell_core::color::master::{Master, encode_composite};
use framewell_core::compositor::{
    ActiveTransition, Domain, Frame, Layer, Output, compose, compose_onto,
};
use framewell_core::model::{
    Clip, ClipKind, ColourIntent, ColourTransfer, PreMapping, Project, Renderer, SourceProfile,
    Transition, TransitionKind,
};
use framewell_core::render::grain::GrainAtlas;
use framewell_core::render::hdr_display::{
    DisplayFacts, SequenceMaster, ViewerRequest, viewer_status,
};
use std::sync::OnceLock;

const CLIP_US: i64 = 1_000_000;

fn atlas() -> &'static GrainAtlas {
    static ATLAS: OnceLock<GrainAtlas> = OnceLock::new();
    ATLAS.get_or_init(GrainAtlas::generate)
}

fn output() -> Output {
    Output {
        width: 1,
        height: 1,
        time_us: 0,
        domain: Domain::Mastered(Master::Pq),
        graphics_white_nits: framewell_core::model::DEFAULT_GRAPHICS_WHITE_NITS,
    }
}

fn frame(code: f32, alpha: f32) -> Frame {
    Frame::new(1, 1, vec![[code, code, code, alpha]]).expect("pixel frame")
}

fn layer<'a>(source: &'a Frame, clip: &'a Clip, transition: Option<ActiveTransition>) -> Layer<'a> {
    Layer {
        source,
        clip,
        lut: None,
        transition,
    }
}

#[test]
fn m06_matched_sdr_pq_and_hlg_whites_stay_stable_through_crossfade_and_translucent_graphics() {
    let sdr = frame(1.0, 1.0);
    let pq = frame(pq_oetf(203.0) as f32, 1.0);
    let hlg = frame(hlg_display_nits_to_signal([203.0; 3])[0] as f32, 1.0);
    let shade = frame(0.0, 0.5);
    let sdr_clip = Clip {
        source_profile: SourceProfile::Rec709,
        ..Clip::default()
    };
    let pq_clip = Clip {
        source_profile: SourceProfile::Pq,
        ..Clip::default()
    };
    let hlg_clip = Clip {
        source_profile: SourceProfile::Hlg,
        ..Clip::default()
    };
    let title = Clip {
        kind: ClipKind::Title,
        ..Clip::default()
    };
    let base = compose(&[layer(&sdr, &sdr_clip, None)], output(), atlas());
    for progress in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let dissolve = Some(ActiveTransition {
            kind: TransitionKind::CrossDissolve,
            progress,
        });
        let with_pq = compose_onto(&base, &[layer(&pq, &pq_clip, dissolve)], output(), atlas());
        let with_hlg = compose_onto(
            &with_pq,
            &[layer(&hlg, &hlg_clip, dissolve)],
            output(),
            atlas(),
        );
        for composed in [&with_pq, &with_hlg] {
            let overlaid =
                compose_onto(composed, &[layer(&shade, &title, None)], output(), atlas());
            let [red, green, blue, _] = overlaid.pixel(0, 0);
            assert!(
                (red - green).abs() < 1e-5 && (green - blue).abs() < 1e-5,
                "tint at progress {progress}: {red} {green} {blue}"
            );
            assert!(
                (red - 0.5 * 0.203).abs() < 0.003 * 0.203,
                "luminance pulse at progress {progress}: {red}"
            );
        }
    }
}

#[test]
fn m07_pre_mapping_recovery_changes_the_sdr_highlight_and_default_reset_restores_reference() {
    let code = pq_oetf(1500.0) as f32;
    let encode = |mapping| {
        let composite = framewell_core::color::master::to_composite(
            framewell_core::color::master::Contributor::Pq,
            Master::Sdr,
            [code; 3],
            mapping,
        );
        encode_composite(Master::Sdr, ColourTransfer::Sdr, composite)[0]
    };
    let reference = encode(PreMapping::default());
    let recovered = encode(PreMapping {
        exposure_stops: 0.0,
        highlight_recovery: 0.8,
    });
    assert!((reference - 0.995_665).abs() < 1e-5);
    assert!((recovered - 0.989_591).abs() < 1e-5);
    assert!(recovered < reference);
    assert_eq!(encode(PreMapping::default()), reference);
}

#[test]
fn m12_display_changes_affect_viewer_status_without_changing_the_sequence_master() {
    let mut project = Project::default();
    project.sequences[0].colour_policy.intent = ColourIntent::Pq;
    let request = |display| ViewerRequest {
        project: Box::new(project.clone()),
        software: false,
        proxies: false,
        grade_unavailable: false,
        source: false,
        media3: false,
        media3_lut_eight_bit: false,
        display,
    };
    let hdr_display = DisplayFacts {
        hdr_types: Some(vec![2]),
        window_hdr: true,
        surface_hdr: false,
    };
    let available = viewer_status(&request(hdr_display), Renderer::Vulkan);
    let disconnected = viewer_status(&request(DisplayFacts::default()), Renderer::Vulkan);
    assert_eq!(available.master, SequenceMaster::Pq);
    assert_eq!(disconnected.master, SequenceMaster::Pq);
    assert_eq!(
        project.sequences[0].colour_policy.master(),
        Some(ColourIntent::Pq)
    );
}

#[test]
fn t08_pq_and_hlg_preserve_highlight_separation_through_the_sdr_rolloff() {
    let encode_pq = |nits| pq_oetf(nits) as f32;
    let encode_hlg = |nits| hlg_display_nits_to_signal([nits; 3])[0] as f32;
    for (master, profile, encode) in [
        (Master::Pq, SourceProfile::Pq, encode_pq as fn(f64) -> f32),
        (
            Master::Hlg,
            SourceProfile::Hlg,
            encode_hlg as fn(f64) -> f32,
        ),
    ] {
        let clip = Clip {
            source_profile: profile,
            ..Clip::default()
        };
        for (nits, reference) in [(100.0, 0.700_143), (600.0, 0.992_347), (900.0, 0.994_139)] {
            let source = frame(encode(nits), 1.0);
            let composite = compose(
                &[layer(&source, &clip, None)],
                Output {
                    domain: Domain::Mastered(master),
                    ..output()
                },
                atlas(),
            );
            let [r, g, b, _] = composite.pixel(0, 0);
            let sdr = encode_composite(master, ColourTransfer::Sdr, [r, g, b].map(f64::from));
            for channel in sdr {
                assert!(
                    (channel - reference).abs() < 0.000_02,
                    "{profile:?} at {nits} nits: {channel}"
                );
            }
        }
    }
}

#[test]
fn t19_zero_alpha_and_superwhite_layers_stay_finite() {
    let transparent = frame(1.0, 0.0);
    let superwhite = frame(1.0, 1.0);
    let sdr_clip = Clip {
        source_profile: SourceProfile::Rec709,
        ..Clip::default()
    };
    let pq_clip = Clip {
        source_profile: SourceProfile::Pq,
        ..Clip::default()
    };
    let empty = compose(&[layer(&transparent, &sdr_clip, None)], output(), atlas());
    let [red, green, blue, alpha] = empty.pixel(0, 0);
    assert!([red, green, blue].iter().all(|channel| channel.is_finite()));
    assert_eq!(alpha, 0.0);
    let bright = compose(&[layer(&superwhite, &pq_clip, None)], output(), atlas());
    assert!(bright.pixel(0, 0).iter().all(|channel| channel.is_finite()));
}

fn program_pixels(frame: &Frame) -> Vec<[f32; 4]> {
    (0..frame.height())
        .flat_map(|y| (0..frame.width()).map(move |x| frame.pixel(x, y)))
        .collect()
}

#[test]
fn t09_changing_the_viewer_route_relabels_the_preview_and_keeps_master_and_program_pixels() {
    let mut project = Project::default();
    project.sequences[0].colour_policy.intent = ColourIntent::Pq;
    let source = frame(0.58, 1.0);
    let clip = Clip::default();
    let layers = [layer(&source, &clip, None)];
    let program_before = program_pixels(&compose(&layers, output(), atlas()));
    let request = |software: bool, media3: bool| ViewerRequest {
        project: Box::new(project.clone()),
        software,
        proxies: false,
        grade_unavailable: false,
        source: false,
        media3,
        media3_lut_eight_bit: false,
        display: DisplayFacts {
            hdr_types: Some(vec![2]),
            window_hdr: true,
            surface_hdr: false,
        },
    };
    let media3 = viewer_status(&request(false, true), Renderer::OpenGlEs);
    let software = viewer_status(&request(true, false), Renderer::Software);
    assert_eq!(media3.master, SequenceMaster::Pq);
    assert_eq!(software.master, media3.master);
    assert_eq!(
        media3.transform,
        framewell_core::render::hdr_display::Transform::Approximate
    );
    assert_eq!(
        software.transform,
        framewell_core::render::hdr_display::Transform::SdrSimulation
    );
    assert_eq!(
        software.reason,
        Some(framewell_core::render::hdr_display::Reason::SoftwareRenderer)
    );
    assert_eq!(
        program_pixels(&compose(&layers, output(), atlas())),
        program_before
    );
}

fn output_at(time_us: i64) -> Output {
    Output {
        time_us,
        ..output()
    }
}

fn display_output(time_us: i64) -> Output {
    Output {
        domain: Domain::Display,
        ..output_at(time_us)
    }
}

#[test]
fn t05_an_outgoing_dissolve_matches_its_target_at_three_timestamps() {
    let source = frame(0.6, 1.0);
    let clip = Clip {
        duration_us: CLIP_US,
        transition_out: Some(Transition {
            kind: TransitionKind::CrossDissolve,
            duration_us: CLIP_US,
            ..Transition::default()
        }),
        ..Clip::default()
    };
    let layers = [layer(&source, &clip, None)];
    for (time_us, expected_alpha) in [(0, 1.0), (CLIP_US / 2, 0.5), (CLIP_US, 0.0)] {
        let [red, green, blue, alpha] =
            compose(&layers, display_output(time_us), atlas()).pixel(0, 0);
        assert!(
            (alpha - expected_alpha).abs() < 1e-5,
            "alpha at {time_us} us was {alpha}"
        );
        if expected_alpha > 0.0 {
            for channel in [red, green, blue] {
                assert!(
                    (channel - 0.6).abs() < 1e-5,
                    "colour at {time_us} us was {channel}"
                );
            }
        }
    }
}

#[test]
fn m13_renders_around_a_flash_match_pixel_for_pixel_in_any_order_and_leave_neighbours_alone() {
    const FLASH: std::ops::Range<i64> = 2_000_000..2_100_000;
    let times = [
        0, 1_000_000, 1_950_000, 2_000_000, 2_050_000, 2_100_000, 2_150_000, 3_000_000,
    ];
    let render_at = |time_us: i64| {
        let source = if FLASH.contains(&time_us) {
            frame(0.95, 1.0)
        } else {
            frame(0.4, 1.0)
        };
        let clip = Clip::default();
        let layers = [layer(&source, &clip, None)];
        program_pixels(&compose(&layers, output_at(time_us), atlas()))
    };
    let sequential: Vec<_> = times.iter().map(|&time_us| render_at(time_us)).collect();
    for index in [5, 0, 7, 2, 4, 1, 6, 3] {
        assert_eq!(
            render_at(times[index]),
            sequential[index],
            "random seek to {} us",
            times[index]
        );
    }
    assert_ne!(sequential[3], sequential[2], "the flash must be visible");
    for index in [1, 2, 5, 6, 7] {
        assert_eq!(
            sequential[index], sequential[0],
            "shot pixels changed at {} us",
            times[index]
        );
    }
}
