//! Compares the GLES compositor with the CPU reference on the same 8-bit inputs.
//!
//! Needs a working EGL and GLES 2 stack. Mesa's software renderer on Linux is enough.
//! Without one, each test prints a skip line and returns, so CI without EGL still passes.

use framewell_core::model::BlendMode;
use framewell_core::render::blend::Rgba;
use framewell_core::render::composite::{Layer, composite_stack};
use framewell_core::render::gpu::{GpuCompositor, GpuError};

const MODES: [BlendMode; 5] = [
    BlendMode::Normal,
    BlendMode::Add,
    BlendMode::Multiply,
    BlendMode::Screen,
    BlendMode::Overlay,
];
/// Each stored 8-bit step rounds by at most 1/510. Three layers stay well inside 3/255.
const TOLERANCE: f32 = 3.0 / 255.0;

fn gpu(width: usize, height: usize) -> Option<GpuCompositor> {
    match GpuCompositor::new(width, height) {
        Ok(compositor) => Some(compositor),
        Err(error) => {
            eprintln!("skipping GPU test: {error}");
            None
        }
    }
}

/// Deterministic pseudo-random 8-bit-quantised pixels, so the CPU and GPU see identical input.
fn pixels(seed: u32, count: usize) -> Vec<Rgba> {
    let mut state = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    (0..count)
        .map(|_| {
            let mut channel = || {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let byte = (state >> 24) as u8;
                f32::from(byte) / 255.0
            };
            [channel(), channel(), channel(), channel()]
        })
        .collect()
}

fn to_u8(out: &[[u8; 4]]) -> Vec<Rgba> {
    out.iter()
        .map(|p| p.map(|c| f32::from(c) / 255.0))
        .collect()
}

fn assert_close(cpu: &[Rgba], gpu: &[[u8; 4]], label: &str) {
    let gpu = to_u8(gpu);
    assert_eq!(cpu.len(), gpu.len());
    for (index, (expected, actual)) in cpu.iter().zip(&gpu).enumerate() {
        for channel in 0..4 {
            let difference = (expected[channel] - actual[channel]).abs();
            assert!(
                difference <= TOLERANCE,
                "{label}: pixel {index} channel {channel}: cpu {} gpu {} (diff {difference})",
                expected[channel],
                actual[channel],
            );
        }
    }
}

#[test]
fn every_mode_matches_the_cpu_reference() {
    let (width, height) = (16, 12);
    let Some(compositor) = gpu(width, height) else {
        return;
    };
    for (mode_index, mode) in MODES.iter().enumerate() {
        let bottom = pixels(1 + mode_index as u32, width * height);
        let top = pixels(100 + mode_index as u32, width * height);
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
        let cpu = composite_stack(width, height, &layers).unwrap();
        let out = compositor.composite(&layers).unwrap();
        assert_close(&cpu, &out, &format!("{mode:?}"));
    }
}

#[test]
fn three_layer_stack_with_mixed_modes_matches_the_cpu_reference() {
    let (width, height) = (8, 8);
    let Some(compositor) = gpu(width, height) else {
        return;
    };
    let a = pixels(7, width * height);
    let b = pixels(8, width * height);
    let c = pixels(9, width * height);
    let layers = [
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
    let cpu = composite_stack(width, height, &layers).unwrap();
    let out = compositor.composite(&layers).unwrap();
    assert_close(&cpu, &out, "three layers");
}

#[test]
fn empty_stack_is_transparent_black() {
    let Some(compositor) = gpu(4, 4) else { return };
    let out = compositor.composite(&[]).unwrap();
    assert_eq!(out, vec![[0u8; 4]; 16]);
}

#[test]
fn size_mismatch_is_rejected_before_any_gl_call() {
    let Some(compositor) = gpu(4, 4) else { return };
    let short = pixels(3, 2);
    let error = compositor
        .composite(&[Layer {
            pixels: &short,
            opacity: 1.0,
            blend: BlendMode::Normal,
        }])
        .unwrap_err();
    assert!(matches!(
        error,
        GpuError::SizeMismatch {
            layer: 0,
            expected: 16,
            actual: 2
        }
    ));
}
