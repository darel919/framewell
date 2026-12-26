use super::{Report, Step};
use crate::compositor::Frame;
use crate::media::ndk::video::Decoder;
use crate::model::{BlendMode, Media, Project, Us};
use crate::render::gles::{self, FramePlan, frame_plan};
use crate::render::software::{FrameSource, argb_from_frame, frame_from_argb, render_frame};
use crate::render::{Lut3d, parse_cube, vulkan};
use serde::Deserialize;
use serde_json::json;
use std::time::Instant;

const SIZE: (usize, usize) = (64, 64);
const GOLDEN_TOLERANCE: u8 = 1;
const LOOK: &str =
    "LUT_3D_SIZE 2\n0 0 0\n0.8 0 0\n0 0.9 0\n0.8 0.9 0\n0 0 1\n0.8 0 1\n0 0.9 1\n0.8 0.9 1\n";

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
    let mut report = Report::default();
    let mut step = "device";
    let result = match input.step {
        Step::Identify => vulkan::fingerprint().map(|gpu| report.gpu = Some(gpu)),
        _ => exercise(input, &mut step, &mut report),
    };
    if let Err(message) = result {
        report.failure = Some(step.into());
        report.detail = Some(message);
    }
    report.elapsed_us = Some(start.elapsed().as_micros() as u64);
    json!({
        "measureFillRate": gles && report.failure.is_none(),
        "report": report
    })
}

fn exercise(input: Run, step: &mut &'static str, report: &mut Report) -> Result<(), String> {
    *step = "pipeline";
    let lut = parse_cube(LOOK).map_err(|e| e.to_string())?;
    let mut gpu = match input.step {
        Step::Vulkan => {
            let mut renderer = vulkan::Renderer::probe(SIZE, &mut report.hardware_import, step)?;
            renderer.preload(&lut)?;
            Gpu::Vulkan(Box::new(renderer))
        }
        Step::OpenGlEs => Gpu::Gles(Box::new(gles::android::Renderer::probe(SIZE, &lut)?)),
        Step::Identify => return Err("No renderer selected".into()),
    };
    *step = "decode";
    let mut decoder = Decoder::open((input.fd, input.offset, input.length), 0, false)?;
    let pixels = argb_from_frame(&decoder.picture(0, Some(SIZE))?);
    let frame = frame_from_argb(SIZE.0, SIZE.1, &pixels).ok_or("Missing decoded probe image")?;
    let source = Fixture { frame, lut };
    let inputs = pixels.repeat(2);
    for mode in [
        BlendMode::Normal,
        BlendMode::Add,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
    ] {
        *step = "render";
        let project = composition(mode)?;
        let plan = frame_plan(&project, 0, SIZE, false, true)?;
        let actual = gpu.argb(&plan, &inputs)?;
        let expected = argb_from_frame(&render_frame(&project, 0, &source)?);
        *step = "mismatch";
        compare(&actual, &expected).map_err(|error| format!("{mode:?}: {error}"))?;
    }
    Ok(())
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

fn compare(actual: &[i32], expected: &[i32]) -> Result<(), String> {
    if actual.len() != expected.len() || expected.is_empty() {
        return Err("Incorrect readback size".into());
    }
    for (i, (&a, &b)) in actual.iter().zip(expected).enumerate() {
        if a.to_ne_bytes()
            .iter()
            .zip(b.to_ne_bytes())
            .any(|(&x, y)| x.abs_diff(y) > GOLDEN_TOLERANCE)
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
