use super::{Request, Route, VULKAN_SURFACE_COLOUR_PARITY_VERIFIED, Video};
use crate::export::delivery::DeliveryTarget;
use crate::export::digest;
use crate::export::issue::Hold;
use crate::export::lossy::{self, Qualification};
use crate::export::range::ExportRange;
use crate::model::{ColourTransfer, Renderer};
use serde::Serialize;

pub const DECISION_VERSION: u32 = 1;

pub struct Facts {
    sequence_id: String,
    range: Option<ExportRange>,
    audio_only: bool,
    encoders: usize,
    bitrate: i64,
}

impl Facts {
    pub fn of(request: &Request) -> Self {
        Self {
            sequence_id: request.project.active_sequence_id.clone(),
            range: request.range,
            audio_only: request.audio_only,
            encoders: request.encoders.len(),
            bitrate: request.preset.video_bitrate,
        }
    }
}

pub fn finish(mut route: Route, facts: Facts) -> Result<Route, String> {
    let fingerprint = route_fingerprint(&route)?;
    route.checkpoint.push_str("|route-v1:");
    route.checkpoint.push_str(&fingerprint);
    route.render_decision = Some(RenderDecision::of(&route, facts)?);
    Ok(route)
}

fn route_fingerprint(route: &Route) -> Result<String, String> {
    let basis = serde_json::to_string(&(
        route.renderer,
        &route.video,
        route.native_audio,
        route.compatibility,
        &route.problem,
        route.target.as_ref(),
        route.zero_copy_requested,
    ))
    .map_err(|error| error.to_string())?;
    Ok(digest::of_text(&basis))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderDecision {
    version: u32,
    intent: &'static str,
    sequence_id: String,
    range: Option<ExportRange>,
    requested_backend: Renderer,
    backend: &'static str,
    encoder: Option<EncoderInput>,
    stages: Vec<Stage>,
    precision: Option<Precision>,
    capability: Capability,
    route_reason: Option<&'static str>,
    warnings: Vec<&'static str>,
    target_fingerprint: Option<String>,
    hard_failures: Vec<Hold>,
    lossy: Option<Qualification>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EncoderInput {
    name: String,
    input_format: i32,
    zero_copy: bool,
    fallback: bool,
}

#[derive(Serialize)]
struct Stage {
    name: &'static str,
    owner: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Precision {
    encoded_bits: u8,
    intermediate: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Capability {
    encoder_candidates: usize,
    android_profile: Option<i32>,
    zero_copy_requested: bool,
    vulkan_surface_colour_parity_verified: bool,
}

impl RenderDecision {
    fn of(route: &Route, facts: Facts) -> Result<Self, String> {
        let target = route.target.as_ref();
        let device = route
            .video
            .as_ref()
            .map_or("unavailable", |video| video.name.as_str());
        let bitrate = facts.bitrate;
        Ok(Self {
            version: DECISION_VERSION,
            intent: if facts.audio_only {
                "audioOnly"
            } else {
                "finalExport"
            },
            sequence_id: facts.sequence_id,
            range: facts.range,
            requested_backend: route.requested,
            backend: backend_name(route),
            encoder: route.video.as_ref().map(EncoderInput::of),
            stages: stages(route),
            precision: if route.unavailable {
                None
            } else {
                target.map(|target| Precision::of(route, target))
            },
            capability: Capability {
                encoder_candidates: facts.encoders,
                android_profile: target.map(|target| target.android_profile),
                zero_copy_requested: route.zero_copy_requested,
                vulkan_surface_colour_parity_verified: VULKAN_SURFACE_COLOUR_PARITY_VERIFIED,
            },
            route_reason: route.compatibility,
            warnings: route.compatibility.into_iter().collect(),
            target_fingerprint: target.map(target_fingerprint).transpose()?,
            hard_failures: route.problem.iter().cloned().collect(),
            lossy: target.map(|target| lossy::qualify(target, bitrate, device)),
        })
    }
}

fn backend_name(route: &Route) -> &'static str {
    if route.unavailable {
        return "unavailable";
    }
    if media3_compatibility(route) {
        return "media3";
    }
    match route.renderer {
        Renderer::Auto => "auto",
        Renderer::Vulkan => "vulkan",
        Renderer::OpenGlEs => "openGlEs",
        Renderer::Software => "software",
    }
}

fn media3_compatibility(route: &Route) -> bool {
    !route.unavailable && route.video.is_none() && route.compatibility.is_some()
}

impl EncoderInput {
    fn of(video: &Video) -> Self {
        Self {
            name: video.name.clone(),
            input_format: video.format,
            zero_copy: video.zero_copy,
            fallback: video.fallback.is_some(),
        }
    }
}

impl Precision {
    fn of(route: &Route, target: &DeliveryTarget) -> Self {
        Self {
            encoded_bits: target.depth,
            intermediate: if media3_compatibility(route) {
                "media3-managed, format unverified"
            } else {
                match route.renderer {
                    Renderer::Software => "float32",
                    Renderer::OpenGlEs | Renderer::Vulkan => "8-bit surface",
                    Renderer::Auto => "unresolved",
                }
            },
        }
    }
}

fn stages(route: &Route) -> Vec<Stage> {
    if route.unavailable {
        return vec![
            Stage {
                name: "composition",
                owner: "not run",
            },
            Stage {
                name: "encode",
                owner: "not run",
            },
        ];
    }
    let mut stages = vec![Stage {
        name: "composition",
        owner: composition_owner(route),
    }];
    if let Some(target) = &route.target {
        if target.colour_transfer() != ColourTransfer::Sdr {
            stages.push(Stage {
                name: "hdrGraphicsWhite",
                owner: "core render mastering",
            });
        }
        if let Some(stage) = output_transform_stage(target.output_transform) {
            stages.push(stage);
        }
    }
    stages.push(Stage {
        name: "encode",
        owner: if route.video.is_some() {
            "ndk encoder"
        } else if media3_compatibility(route) {
            "media3 transformer"
        } else {
            "not applicable"
        },
    });
    stages
}

fn output_transform_stage(
    transform: Option<crate::export::delivery::OutputTransform>,
) -> Option<Stage> {
    let name = match transform? {
        crate::export::delivery::OutputTransform::SdrMasterToDiffuseWhite203 => {
            "sdrToDiffuseWhite203"
        }
        crate::export::delivery::OutputTransform::HdrMasterToRec709V2 => "hdrToSdrRec709V2",
        crate::export::delivery::OutputTransform::PqMasterToHlgV1 => "pqMasterToHlgV1",
        crate::export::delivery::OutputTransform::HlgMasterToPqV1 => "hlgMasterToPqV1",
    };
    Some(Stage {
        name,
        owner: "core color mastering",
    })
}

fn composition_owner(route: &Route) -> &'static str {
    if media3_compatibility(route) {
        return "media3 transformer";
    }
    match route.renderer {
        Renderer::Auto => "unresolved renderer",
        Renderer::Vulkan => "vulkan compositor",
        Renderer::OpenGlEs => "gles compositor",
        Renderer::Software => "software compositor",
    }
}

fn target_fingerprint(target: &DeliveryTarget) -> Result<String, String> {
    serde_json::to_string(target)
        .map(|json| digest::of_text(&json))
        .map_err(|error| error.to_string())
}
