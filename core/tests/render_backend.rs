//! Backend choice and parity. Every backend that can be created here runs the same blend
//! cases as the CPU reference. A backend that cannot be created is named and skipped.

use framewell_core::model::BlendMode;
use framewell_core::render::backend::{Active, Compositor, Probe, Requested, create, resolve};
use framewell_core::render::composite::{Layer, composite_stack};
use serde_json::json;

const MODES: [BlendMode; 5] = [
    BlendMode::Normal,
    BlendMode::Add,
    BlendMode::Multiply,
    BlendMode::Screen,
    BlendMode::Overlay,
];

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
fn auto_takes_the_best_backend_that_runs_and_reports_what_it_skipped() {
    let selection = resolve(Requested::Auto, &probe(err("no driver"), ok()));
    assert_eq!(selection.active, Active::Gles);
    assert_eq!(
        selection.fallback_reason.as_deref(),
        Some("Vulkan: no driver")
    );
}

#[test]
fn auto_with_vulkan_running_reports_no_fallback() {
    let selection = resolve(Requested::Auto, &probe(ok(), ok()));
    assert_eq!(selection.active, Active::Vulkan);
    assert_eq!(selection.fallback_reason, None);
}

#[test]
fn auto_lands_on_software_when_no_gpu_backend_runs() {
    let selection = resolve(Requested::Auto, &probe(err("v"), err("g")));
    assert_eq!(selection.active, Active::Software);
    assert_eq!(
        selection.fallback_reason.as_deref(),
        Some("Vulkan: v; OpenGL ES: g")
    );
}

#[test]
fn a_named_backend_that_cannot_run_falls_back_and_says_why() {
    let vulkan = resolve(Requested::Vulkan, &probe(err("not built"), ok()));
    assert_eq!(vulkan.requested, Requested::Vulkan);
    assert_eq!(vulkan.active, Active::Gles);
    assert_eq!(vulkan.fallback_reason.as_deref(), Some("Vulkan: not built"));

    let gles = resolve(Requested::Gles, &probe(ok(), err("no EGL")));
    assert_eq!(gles.active, Active::Software);
    assert_eq!(gles.fallback_reason.as_deref(), Some("OpenGL ES: no EGL"));
}

#[test]
fn software_is_always_granted_without_a_reason() {
    let selection = resolve(Requested::Software, &probe(err("v"), err("g")));
    assert_eq!(selection.active, Active::Software);
    assert_eq!(selection.fallback_reason, None);
}

#[test]
fn selection_serialises_for_the_jni_report() {
    let selection = resolve(Requested::Auto, &probe(err("no driver"), ok()));
    let value = serde_json::to_value(&selection).unwrap();
    assert_eq!(
        value,
        json!({"requested": "auto", "active": "gles", "fallbackReason": "Vulkan: no driver"})
    );
}

#[test]
fn vulkan_has_no_compositor_yet() {
    assert!(create(Active::Vulkan).is_err());
}

fn pixels(seed: u32, count: usize) -> Vec<[f32; 4]> {
    let mut state = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    (0..count)
        .map(|_| {
            let mut channel = || {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                f32::from((state >> 24) as u8) / 255.0
            };
            [channel(), channel(), channel(), channel()]
        })
        .collect()
}

/// Runs every blend mode and a three-layer stack through `backend`, and compares with the
/// CPU reference computed from the same 8-bit inputs.
fn check_against_reference(backend: &mut dyn Compositor, tolerance: f32) {
    let (width, height) = (12, 10);
    for (index, mode) in MODES.iter().enumerate() {
        let bottom = pixels(1 + index as u32, width * height);
        let top = pixels(50 + index as u32, width * height);
        let layers = [
            Layer {
                pixels: &bottom,
                opacity: 1.0,
                blend: BlendMode::Normal,
            },
            Layer {
                pixels: &top,
                opacity: 0.6,
                blend: *mode,
            },
        ];
        let reference = composite_stack(width, height, &layers).unwrap();
        let out = backend.composite(width, height, &layers).unwrap();
        assert_matches(&reference, &out, tolerance, &format!("{mode:?}"));
    }
    let a = pixels(7, width * height);
    let b = pixels(8, width * height);
    let c = pixels(9, width * height);
    let stack = [
        Layer {
            pixels: &a,
            opacity: 1.0,
            blend: BlendMode::Normal,
        },
        Layer {
            pixels: &b,
            opacity: 0.5,
            blend: BlendMode::Screen,
        },
        Layer {
            pixels: &c,
            opacity: 0.8,
            blend: BlendMode::Overlay,
        },
    ];
    let reference = composite_stack(width, height, &stack).unwrap();
    let out = backend.composite(width, height, &stack).unwrap();
    assert_matches(&reference, &out, tolerance, "three layers");
}

fn assert_matches(reference: &[[f32; 4]], out: &[[u8; 4]], tolerance: f32, label: &str) {
    assert_eq!(reference.len(), out.len(), "{label}: length");
    for (index, (expected, actual)) in reference.iter().zip(out).enumerate() {
        for channel in 0..4 {
            let got = f32::from(actual[channel]) / 255.0;
            let difference = (expected[channel] - got).abs();
            assert!(
                difference <= tolerance,
                "{label}: pixel {index} channel {channel}: reference {} got {got}",
                expected[channel]
            );
        }
    }
}

#[test]
fn software_backend_matches_the_reference_within_one_step() {
    let mut backend = create(Active::Software).unwrap();
    assert_eq!(backend.active(), Active::Software);
    check_against_reference(backend.as_mut(), 1.0 / 255.0);
}

#[test]
fn gles_backend_matches_the_reference_when_it_can_be_created() {
    match create(Active::Gles) {
        Ok(mut backend) => {
            assert_eq!(backend.active(), Active::Gles);
            check_against_reference(backend.as_mut(), 3.0 / 255.0);
        }
        Err(error) => eprintln!("skipping GLES parity: {error}"),
    }
}
