use super::block;
use super::pixels::{rgba_bytes, within_tolerance};
use super::scenes::Case;
use crate::compositor::Frame;
use crate::export::route::{self, BUFFERS, SDR, Video};
use crate::media::ndk::encode::{Encoder, Settings};
use crate::media::ndk::video::Decoder;
use crate::model::Renderer;
use crate::render::software::argb_from_frame;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::path::Path;

const MIME: &str = "video/avc";
const BITRATE: i32 = 8_000_000;
const FRAME_RATE: f32 = 30.0;
const FRAME_US: i64 = 33_333;
const TOLERANCE: u8 = 8;

pub enum Verdict {
    Pass,
    Missing(String),
    Fail(String),
}

struct EncoderInput {
    name: String,
    format: i32,
}

pub fn verify(scene: &Case, temp_dir: &Path, encoders: &[route::Encoder]) -> Verdict {
    let reference = match super::reference(scene.name) {
        Ok(reference) => reference,
        Err(reason) => return Verdict::Fail(reason),
    };
    if reference.pixels.iter().any(|pixel| pixel[3] != 255) {
        return Verdict::Missing(
            "the scene has transparent pixels, which an H.264 export does not carry".into(),
        );
    }
    let Some((name, format)) = route::encoder_input(encoders, BUFFERS) else {
        return Verdict::Missing("no hardware H.264 encoder accepts NV12 or I420 input".into());
    };
    let source = scene.frame.software();
    let path = temp_dir.join(format!("golden-export-{}.mp4", scene.name));
    let input = EncoderInput { name, format };
    let verdict = round_trip(&block::upscale(&source), &path, input)
        .and_then(|decoded| block::sample_centres(&decoded, (source.width(), source.height())))
        .and_then(|sampled| {
            let captured = rgba_bytes(&argb_from_frame(&sampled));
            within_tolerance(
                scene.name,
                &captured,
                &reference.pixels,
                reference.width,
                TOLERANCE,
            )
        });
    match verdict {
        Ok(()) => Verdict::Pass,
        Err(reason) => Verdict::Fail(reason),
    }
}

fn round_trip(frame: &Frame, path: &Path, input: EncoderInput) -> Result<Frame, String> {
    let result = encode(frame, path, input).and_then(|()| decode(path));
    let removed =
        std::fs::remove_file(path).map_err(|error| format!("cannot delete the temp file: {error}"));
    match (result, removed) {
        (Ok(decoded), Ok(())) => Ok(decoded),
        (Err(reason), _) | (Ok(_), Err(reason)) => Err(reason),
    }
}

fn encode(frame: &Frame, path: &Path, input: EncoderInput) -> Result<(), String> {
    let path = path
        .to_str()
        .ok_or("the temp directory is not valid UTF-8")?;
    let video = Video {
        renderer: Renderer::Software,
        name: input.name,
        format: input.format,
        transfer: SDR,
        convert_sdr: false,
        zero_copy: false,
        fallback: None,
    };
    let settings = Settings {
        mime: MIME,
        bitrate: BITRATE,
        size: (frame.width(), frame.height()),
        fps: FRAME_RATE,
        high_profile: false,
        video: &video,
    };
    let (mut encoder, _) = Encoder::video(settings, path)?;
    encoder.picture(frame, 0, false)?;
    encoder.finish(false, FRAME_US)
}

fn decode(path: &Path) -> Result<Frame, String> {
    let file =
        File::open(path).map_err(|error| format!("cannot reopen the encoded file: {error}"))?;
    let length = file.metadata().map_err(|error| error.to_string())?.len();
    let length = i64::try_from(length).map_err(|_| "the encoded file is too large".to_owned())?;
    let mut decoder = Decoder::open((file.as_raw_fd(), 0, length), 0, 0, false)?;
    decoder.picture(0, None)
}
