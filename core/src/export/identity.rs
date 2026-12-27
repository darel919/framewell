use crate::model::Rate;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: String,
    pub video_mime: String,
    pub video_bitrate: i64,
    pub frame_rate: Rate,
    pub hdr: bool,
    pub short_edge: i64,
    pub delivery: Option<String>,
}

pub fn export_identity(
    snapshot_sha256: &str,
    preset: &Preset,
    audio_only: bool,
    start_us: i64,
    end_us: Option<i64>,
    sequence_id: Option<&str>,
    hdr_override: Option<&str>,
) -> String {
    let end = end_us.map_or_else(|| "end".to_owned(), |end| end.to_string());
    let sequence = sequence_id.map(|id| format!("sequence={id}"));
    let hdr = hdr_override.map(|intent| format!("hdr-override={intent}"));
    [
        snapshot_sha256.to_owned(),
        encoder_identity(preset),
        audio_only.to_string(),
        start_us.to_string(),
        end,
    ]
    .into_iter()
    .chain(sequence)
    .chain(hdr)
    .collect::<Vec<_>>()
    .join("|")
}

fn encoder_identity(preset: &Preset) -> String {
    let (num, den) = preset.frame_rate.parts();
    [
        preset.id.clone(),
        preset.video_mime.clone(),
        preset.video_bitrate.to_string(),
        format!("Rate(num={num}, den={den})"),
        preset.hdr.to_string(),
        preset.short_edge.to_string(),
        preset.delivery.clone().unwrap_or_else(|| "null".to_owned()),
    ]
    .join(",")
}
