use super::identity::BuildIdentity;
use serde::{Deserialize, Serialize};

const PREVIEW_HEIGHTS: [i64; 3] = [2160, 1080, 720];
const UHD_HEIGHT: i64 = 2160;
const LOWEST_PREVIEW_HEIGHT: i64 = 540;
const PREVIEW_FPS: f32 = 30.0;
const SAFETY_FACTOR: f32 = 2.0;
const MAX_VIDEO_TRACKS: i64 = 4;
const MAX_AUDIO_TRACKS: i64 = 8;
const AUDIO_CPU_SHARE: f32 = 0.5;
const MAX_PROXY_HEIGHT: i64 = 720;
const MEGA: f32 = 1_000_000.0;
const TEST_CLIP_PIXELS: f32 = 921_600.0;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileRequest {
    pub identity: BuildIdentity,
    pub measurements: Measurements,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Measurements {
    pub codec: Codec,
    pub h264: Option<H264>,
    pub fill_rate_mpx_per_sec: Option<f32>,
    pub storage_mb_per_sec: f32,
    pub recording_latency_us: i64,
    pub audio_mix_cost_per_track: Option<f32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Codec {
    pub max_instances: i64,
    #[serde(rename = "supports4k")]
    pub supports_4k: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct H264 {
    pub encode_fps: f32,
    pub decode_fps: f32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceProfile {
    pub version_code: i64,
    pub fingerprint: String,
    pub max_codec_instances: i64,
    #[serde(rename = "supports4k")]
    pub supports_4k: bool,
    pub h264_encode_fps: Option<f32>,
    pub h264_decode_fps: Option<f32>,
    pub fill_rate_mpx_per_sec: Option<f32>,
    pub storage_mb_per_sec: f32,
    pub recording_latency_us: i64,
    pub max_preview_height: i64,
    pub max_video_tracks: i64,
    pub max_audio_tracks: i64,
    pub proxy_height: i64,
}

pub fn profile(request: ProfileRequest) -> DeviceProfile {
    let measurements = request.measurements;
    let preview_height = max_preview_height(&measurements);
    let h264 = measurements.h264.as_ref();
    DeviceProfile {
        version_code: request.identity.version_code,
        fingerprint: request.identity.fingerprint,
        max_codec_instances: measurements.codec.max_instances,
        supports_4k: measurements.codec.supports_4k,
        h264_encode_fps: h264.map(|h264| h264.encode_fps),
        h264_decode_fps: h264.map(|h264| h264.decode_fps),
        fill_rate_mpx_per_sec: measurements.fill_rate_mpx_per_sec,
        storage_mb_per_sec: measurements.storage_mb_per_sec,
        recording_latency_us: measurements.recording_latency_us,
        max_preview_height: preview_height,
        max_video_tracks: (measurements.codec.max_instances - 1).clamp(1, MAX_VIDEO_TRACKS),
        max_audio_tracks: audio_track_budget(measurements.audio_mix_cost_per_track),
        proxy_height: MAX_PROXY_HEIGHT.min(preview_height),
    }
}

fn audio_track_budget(cost_per_track: Option<f32>) -> i64 {
    cost_per_track.map_or(1, |cost| {
        ((AUDIO_CPU_SHARE / (cost * SAFETY_FACTOR)) as i64).clamp(1, MAX_AUDIO_TRACKS)
    })
}

fn max_preview_height(measurements: &Measurements) -> i64 {
    let decode_mpx = measurements
        .h264
        .as_ref()
        .map_or(0.0, |h264| h264.decode_fps * TEST_CLIP_PIXELS / MEGA);
    let fill_mpx = measurements.fill_rate_mpx_per_sec.unwrap_or(0.0);
    PREVIEW_HEIGHTS
        .into_iter()
        .find(|&height| {
            (height < UHD_HEIGHT || measurements.codec.supports_4k)
                && decode_mpx >= required_mpx(height)
                && fill_mpx >= required_mpx(height)
        })
        .unwrap_or(LOWEST_PREVIEW_HEIGHT)
}

fn required_mpx(height: i64) -> f32 {
    let width = height * 16 / 9;
    (height as f32) * (width as f32) * PREVIEW_FPS * SAFETY_FACTOR / MEGA
}
