use super::Request;
use super::hold::RouteProblem;
use crate::export::delivery::DeliveryTarget;
use crate::model::{ColourTransfer, Renderer};
use serde::{Deserialize, Serialize};

pub const PLANAR: i32 = 19;
pub const SEMIPLANAR: i32 = 21;
pub const P010: i32 = 54;
pub const SURFACE: i32 = 0x7f000789;
const MAIN10: &[i32] = &[P010];
const SURFACE_ONLY: &[i32] = &[SURFACE];
pub(super) const VULKAN_SURFACE_COLOUR_PARITY_VERIFIED: bool = false;
pub(crate) const BUFFERS: &[i32] = &[SEMIPLANAR, PLANAR];
pub(crate) const SDR: i32 = 3;

#[derive(Deserialize)]
pub(crate) struct Encoder {
    name: String,
    formats: Vec<i32>,
    #[serde(default)]
    pub(super) profiles: Vec<i32>,
}

pub(crate) fn encoder_input(encoders: &[Encoder], formats: &[i32]) -> Option<(String, i32)> {
    encoders.iter().find_map(|encoder| {
        let &format = formats
            .iter()
            .find(|format| encoder.formats.contains(format))?;
        Some((encoder.name.clone(), format))
    })
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Video {
    pub renderer: Renderer,
    pub name: String,
    pub format: i32,
    pub transfer: i32,
    pub convert_sdr: bool,
    #[serde(default)]
    pub zero_copy: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback: Option<Box<Video>>,
}

pub(super) fn video_plan(
    encoders: &[Encoder],
    renderer: Renderer,
    target: &DeliveryTarget,
) -> Result<Video, RouteProblem> {
    let formats = match (renderer, target.depth) {
        (_, 10) => MAIN10,
        (Renderer::OpenGlEs, _) => SURFACE_ONLY,
        _ => BUFFERS,
    };
    encoder_video(encoders, renderer, target, formats)
}

fn encoder_video(
    encoders: &[Encoder],
    renderer: Renderer,
    target: &DeliveryTarget,
    formats: &[i32],
) -> Result<Video, RouteProblem> {
    let (name, format) = encoders
        .iter()
        .filter(|encoder| encoder.profiles.contains(&target.android_profile))
        .find_map(|encoder| encoder_input(std::slice::from_ref(encoder), formats))
        .ok_or(RouteProblem::NoEncoderForProfile)?;
    Ok(Video {
        renderer,
        name,
        format,
        transfer: target.android_transfer(),
        convert_sdr: false,
        zero_copy: false,
        fallback: None,
    })
}

pub(super) fn with_zero_copy(
    copy: Video,
    request: &Request,
    target: &DeliveryTarget,
    reversed: bool,
) -> Video {
    if reversed || copy.renderer != Renderer::Vulkan || !zero_copy_eligible(target) {
        return copy;
    }
    match encoder_video(&request.encoders, Renderer::Vulkan, target, SURFACE_ONLY) {
        Ok(surface) => Video {
            zero_copy: true,
            fallback: Some(Box::new(copy)),
            ..surface
        },
        Err(_) => copy,
    }
}

pub(crate) fn zero_copy_eligible(target: &DeliveryTarget) -> bool {
    VULKAN_SURFACE_COLOUR_PARITY_VERIFIED
        && target.depth == 8
        && target.colour_transfer() == ColourTransfer::Sdr
        && target.android_standard() == 1
        && target.android_range() == 2
        && target.android_transfer() == SDR
}
