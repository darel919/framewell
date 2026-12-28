use super::Report;
use super::Step;
use super::checks::{Checks, Failed};
use crate::compositor::Frame;
use crate::media::ndk::video::Decoder;
use crate::model::{BlendMode, Media, Project, Us};
use crate::render::gles::{self, FramePlan, frame_plan};
use crate::render::software::{FrameSource, argb_from_frame, frame_from_argb, render_frame};
use crate::render::{Lut3d, LutDomain, parse_cube, vulkan};
use serde::Deserialize;
use serde_json::json;
use std::time::Instant;

const SIZE: (usize, usize) = (64, 64);
const ATLAS_SIZE: usize = 65;
const GOLDEN_TOLERANCE: u8 = 1;
const LOOK: &str =
    "LUT_3D_SIZE 2\n0 0 0\n0.8 0 0\n0 0.9 0\n0.8 0.9 0\n0 0 1\n0.8 0 1\n0 0.9 1\n0.8 0.9 1\n";
const MODES: [BlendMode; 5] = [
    BlendMode::Normal,
    BlendMode::Add,
    BlendMode::Multiply,
    BlendMode::Screen,
    BlendMode::Overlay,
];

#[derive(Deserialize)]
pub struct Run {
    step: Step,
    fd: i32,
    offset: i64,
    length: i64,
}

pub fn run(input: Run) -> serde_json::Value {
    let gles = input.step == Step::OpenGlEs;
    let start = Instant::now();
    let mut checks = Checks::default();
    let mut report = Report::default();
    let outcome = match input.step {
        Step::Identify => checks
            .run("device", vulkan::fingerprint())
            .map(|gpu| report.gpu = Some(gpu)),
        Step::Vulkan => {
            report.hdr_window = vulkan::hdr_window_supported();
            exercise(&input, &mut checks)
        }
        Step::OpenGlEs => exercise(&input, &mut checks),
    };
    if let Err(failed) = outcome {
        report.failure = Some(failed.step.into());
        report.detail = Some(failed.message);
    }
    report.checks = checks.into_entries();
    report.elapsed_us = Some(start.elapsed().as_micros() as u64);
    json!({
        "measureFillRate": gles && report.failure.is_none(),
        "report": report
    })
}

fn exercise(input: &Run, checks: &mut Checks) -> Result<(), Failed> {
    let lut = checks.run("fixture", parse_cube(LOOK).map_err(|e| e.to_string()))?;
    let mut gpu = match input.step {
        Step::Vulkan => Gpu::Vulkan(Box::new(open_vulkan(&lut, checks)?)),
        Step::OpenGlEs => Gpu::Gles(Box::new(open_gles(&lut, checks)?)),
        Step::Identify => {
            return Err(Failed {
                step: "device",
                message: "No renderer selected".into(),
            });
        }
    };
    let (pixels, frame) = checks.run("decode", decode_clip(input))?;
    if let Gpu::Vulkan(renderer) = &mut gpu {
        checks.run(
            "decodeImage",
            renderer
                .round_trip(&pixels)
                .and_then(|uploaded| compare(&uploaded, &pixels, 0)),
        )?;
    }
    let source = Fixture { frame, lut };
    let inputs = pixels.repeat(2);
    let renders = checks.run("render", render_modes(&mut gpu, &source, &inputs))?;
    checks.run("compare", compare_modes(&renders))
}

fn open_vulkan(lut: &Lut3d, checks: &mut Checks) -> Result<vulkan::Renderer, Failed> {
    let mut renderer = vulkan::Renderer::probe(SIZE, checks)?;
    checks.run("lutAtlas", renderer.preload(&atlas_fixture()))?;
    checks.run("lut", renderer.preload(lut))?;
    Ok(renderer)
}

fn open_gles(lut: &Lut3d, checks: &mut Checks) -> Result<gles::android::Renderer, Failed> {
    let mut renderer = checks.run("pipelines", gles::android::Renderer::probe(SIZE, lut))?;
    checks.run("lutAtlas", renderer.preload(&atlas_fixture()))?;
    checks.run("lut", renderer.preload(lut))?;
    Ok(renderer)
}

fn atlas_fixture() -> Lut3d {
    let edge = ATLAS_SIZE;
    let top = (edge - 1) as f32;
    let rgb = (0..edge * edge * edge)
        .flat_map(|index| {
            let (blue, green, red) = (index / (edge * edge), (index / edge) % edge, index % edge);
            [red, green, blue].map(|channel| channel as f32 / top)
        })
        .collect();
    Lut3d {
        size: edge,
        rgb,
        domain: LutDomain::UNIT,
    }
}

fn decode_clip(input: &Run) -> Result<(Vec<i32>, Frame), String> {
    let mut decoder = Decoder::open((input.fd, input.offset, input.length), 0, 0, false)?;
    let pixels = argb_from_frame(&decoder.picture(0, Some(SIZE))?);
    let frame = frame_from_argb(SIZE.0, SIZE.1, &pixels).ok_or("Missing decoded probe image")?;
    Ok((pixels, frame))
}

struct Rendered {
    mode: BlendMode,
    actual: Vec<i32>,
    expected: Vec<i32>,
}

fn render_modes(gpu: &mut Gpu, source: &Fixture, inputs: &[i32]) -> Result<Vec<Rendered>, String> {
    MODES
        .into_iter()
        .map(|mode| render_mode(gpu, source, inputs, mode))
        .collect()
}

fn render_mode(
    gpu: &mut Gpu,
    source: &Fixture,
    inputs: &[i32],
    mode: BlendMode,
) -> Result<Rendered, String> {
    let project = composition(mode)?;
    let plan = frame_plan(&project, 0, SIZE, false, true)?;
    let actual = gpu.argb(&plan, inputs)?;
    let expected = argb_from_frame(&render_frame(&project, 0, source)?);
    Ok(Rendered {
        mode,
        actual,
        expected,
    })
}

fn compare_modes(renders: &[Rendered]) -> Result<(), String> {
    renders.iter().try_for_each(|render| {
        compare(&render.actual, &render.expected, GOLDEN_TOLERANCE)
            .map_err(|error| format!("{:?}: {error}", render.mode))
    })
}

enum Gpu {
    Vulkan(Box<vulkan::Renderer>),
    Gles(Box<gles::android::Renderer>),
}

impl Gpu {
    fn argb(&mut self, plan: &FramePlan, pixels: &[i32]) -> Result<Vec<i32>, String> {
        match self {
            Self::Vulkan(renderer) => renderer.argb(plan, pixels),
            Self::Gles(renderer) => renderer.argb(plan, pixels),
        }
    }
}

fn composition(mode: BlendMode) -> Result<Project, String> {
    serde_json::from_value(json!({
        "activeSequenceId": "probe",
        "media": [{"id":"clip","kind":"video","uri":"probe.mp4","durationUs":1000000,"width":64,"height":64}],
        "sequences": [{"id":"probe","width":64,"height":64,"tracks":[
            {"id":"base","kind":"video","clips":[{
                "id":"base","mediaId":"clip","durationUs":1000000
            }]},
            {"id":"over","kind":"video","clips":[{
                "id":"over","mediaId":"clip","durationUs":1000000,"blendMode":mode,
                "sourceProfile":"appleLog2","lutPath":"","lutIntensity":0.8,
                "color":{"saturation":0.9},
                "transform":{"scale":0.75,"opacity":0.7}
            }]}
        ]}]
    }))
    .map_err(|e| e.to_string())
}

fn compare(actual: &[i32], expected: &[i32], tolerance: u8) -> Result<(), String> {
    if actual.len() != expected.len() || expected.is_empty() {
        return Err("Incorrect readback size".into());
    }
    for (i, (&a, &b)) in actual.iter().zip(expected).enumerate() {
        if a.to_ne_bytes()
            .iter()
            .zip(b.to_ne_bytes())
            .any(|(&x, y)| x.abs_diff(y) > tolerance)
        {
            return Err(format!("Pixel {i}: received {a:08x}, expected {b:08x}"));
        }
    }
    Ok(())
}

struct Fixture {
    frame: Frame,
    lut: Lut3d,
}

impl FrameSource for Fixture {
    fn frame(&self, _: &Media, _: Us) -> Result<Frame, String> {
        Ok(self.frame.clone())
    }

    fn lut(&self, _: &str) -> Result<Lut3d, String> {
        Ok(self.lut.clone())
    }
}
