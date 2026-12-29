pub mod custom;
mod delivery;
mod generic;

use crate::export::geometry;
use crate::model::ColourIntent;
use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Generic,
    Delivery,
    Custom,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Codec {
    H264,
    Hevc,
    Av1,
}

impl Codec {
    pub fn id(self) -> &'static str {
        match self {
            Self::H264 => "h264",
            Self::Hevc => "hevc",
            Self::Av1 => "av1",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::H264 => "video/avc",
            Self::Hevc => "video/hevc",
            Self::Av1 => "video/av01",
        }
    }

    pub fn efficiency(self) -> f64 {
        match self {
            Self::H264 => 1.0,
            Self::Hevc => 0.6,
            Self::Av1 => 0.5,
        }
    }

    pub fn hdr_variants(self) -> &'static [bool] {
        match self {
            Self::H264 => &[false],
            Self::Hevc | Self::Av1 => &[false, true],
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct FrameRate {
    pub num: i64,
    pub den: i64,
}

impl FrameRate {
    pub fn whole(fps: i64) -> Self {
        Self { num: fps, den: 1 }
    }

    pub fn nominal(self) -> i64 {
        (self.num + self.den / 2) / self.den
    }

    pub fn label(self) -> String {
        if self.num % self.den == 0 {
            self.nominal().to_string()
        } else {
            format!("{:.2}", self.num as f64 / self.den as f64)
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct BitrateRange {
    pub min: i64,
    pub max: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: String,
    pub kind: Kind,
    pub codec: Codec,
    pub short_edge: i64,
    pub frame_rate: FrameRate,
    pub video_mime: &'static str,
    pub video_bitrate: i64,
    pub video_bitrate_range: BitrateRange,
    pub hdr: bool,
    pub exact: bool,
    pub delivery: Option<&'static str>,
}

impl Preset {
    pub fn output_for(&self, source: geometry::Size) -> Option<geometry::Size> {
        geometry::output_size(
            source,
            geometry::Preset {
                short_edge: self.short_edge,
                exact: self.exact,
                delivery_target: self.delivery.is_some(),
            },
        )
    }
}

#[derive(Debug, Serialize)]
pub struct CatalogEntry {
    pub preset: Preset,
    pub output: geometry::Size,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MasterPresetImpact {
    pub preset_id: String,
    pub from_target: Option<&'static str>,
    pub to_target: Option<&'static str>,
}

pub fn master_change_impacts(from: ColourIntent, to: ColourIntent) -> Vec<MasterPresetImpact> {
    if from == to {
        return Vec::new();
    }
    all()
        .into_iter()
        .filter_map(|preset| {
            let from_target = target_for(preset.hdr, from);
            let to_target = target_for(preset.hdr, to);
            (from_target != to_target).then_some(MasterPresetImpact {
                preset_id: preset.id,
                from_target,
                to_target,
            })
        })
        .collect()
}

fn target_for(hdr: bool, master: ColourIntent) -> Option<&'static str> {
    if !hdr {
        return Some("rec709");
    }
    match master {
        ColourIntent::Pq => Some("pq"),
        ColourIntent::Hlg => Some("hlg"),
        ColourIntent::Automatic | ColourIntent::Rec709 => None,
    }
}

pub fn catalog(source: geometry::Size) -> Vec<CatalogEntry> {
    all()
        .into_iter()
        .filter_map(|preset| {
            let output = preset.output_for(source)?;
            Some(CatalogEntry { preset, output })
        })
        .collect()
}

pub fn resolve(id: &str) -> Option<Preset> {
    all()
        .into_iter()
        .find(|preset| preset.id == id)
        .or_else(|| custom::short_edge_of(id).map(custom::preset))
}

pub(crate) fn all() -> Vec<Preset> {
    let mut presets = generic::all();
    presets.extend(delivery::all());
    presets
}

pub use master_change_impacts as impact_of_master_change;
