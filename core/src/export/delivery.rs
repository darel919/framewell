use super::identity::Preset;
use crate::model::ColourTransfer;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryTarget {
    pub mime: String,
    pub container: Container,
    pub primaries: u8,
    pub transfer: u8,
    pub matrix: u8,
    pub full_range: bool,
    pub depth: u8,
    pub subsampling: u8,
    pub profile: u8,
    pub android_profile: i32,
    pub require_container_colour: bool,
    pub metadata_policy: MetadataPolicy,
    pub peak_nits: u16,
    pub intent: RenderIntent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_transform: Option<OutputTransform>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OutputTransform {
    SdrMasterToDiffuseWhite203,
    HdrMasterToRec709V2,
    PqMasterToHlgV1,
    HlgMasterToPqV1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Container {
    Mp4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MetadataPolicy {
    OmitUnverified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderIntent {
    FinalExport,
}

impl DeliveryTarget {
    pub fn resolve(preset: &Preset, transfer: ColourTransfer) -> Result<Self, &'static str> {
        Self::build(preset, transfer, None)
    }

    pub fn resolve_sdr_override(
        preset: &Preset,
        transfer: ColourTransfer,
    ) -> Result<Self, &'static str> {
        Self::resolve_master_override(preset, ColourTransfer::Sdr, transfer)
    }

    pub fn resolve_master_override(
        preset: &Preset,
        master: ColourTransfer,
        transfer: ColourTransfer,
    ) -> Result<Self, &'static str> {
        let output_transform = match (master, transfer) {
            (ColourTransfer::Sdr, ColourTransfer::Pq | ColourTransfer::Hlg) => {
                Some(OutputTransform::SdrMasterToDiffuseWhite203)
            }
            (ColourTransfer::Pq | ColourTransfer::Hlg, ColourTransfer::Sdr) => {
                Some(OutputTransform::HdrMasterToRec709V2)
            }
            (ColourTransfer::Pq, ColourTransfer::Hlg) => Some(OutputTransform::PqMasterToHlgV1),
            (ColourTransfer::Hlg, ColourTransfer::Pq) => Some(OutputTransform::HlgMasterToPqV1),
            _ => None,
        };
        Self::build(preset, transfer, output_transform)
    }

    fn build(
        preset: &Preset,
        transfer: ColourTransfer,
        output_transform: Option<OutputTransform>,
    ) -> Result<Self, &'static str> {
        let (transfer, primaries, depth, peak_nits) = match transfer {
            ColourTransfer::Sdr => (1, 1, 8, 100),
            ColourTransfer::Pq => (16, 9, 10, 1000),
            ColourTransfer::Hlg => (18, 9, 10, 1000),
            ColourTransfer::Other => return Err("unresolved delivery transfer"),
        };
        let (profile, android_profile) = match (preset.video_mime.as_str(), depth) {
            ("video/avc", 8) => (100, 8),
            ("video/hevc", 8) => (1, 1),
            ("video/hevc", 10) => (2, 2),
            ("video/av01", 8) => (0, 1),
            ("video/av01", 10) => (0, 2),
            _ => return Err("unsupported delivery codec and depth"),
        };
        Ok(Self {
            mime: preset.video_mime.clone(),
            container: Container::Mp4,
            primaries,
            transfer,
            matrix: primaries,
            full_range: false,
            depth,
            subsampling: 1,
            profile,
            android_profile,
            require_container_colour: preset.delivery.is_some() || depth > 8,
            metadata_policy: MetadataPolicy::OmitUnverified,
            peak_nits,
            intent: RenderIntent::FinalExport,
            output_transform,
        })
    }

    pub fn colour_transfer(&self) -> ColourTransfer {
        match self.transfer {
            16 => ColourTransfer::Pq,
            18 => ColourTransfer::Hlg,
            _ => ColourTransfer::Sdr,
        }
    }

    pub fn android_transfer(&self) -> i32 {
        match self.transfer {
            16 => 6,
            18 => 7,
            _ => super::route::SDR,
        }
    }

    pub fn android_standard(&self) -> i32 {
        match self.primaries {
            9 => 6,
            _ => 1,
        }
    }

    pub fn android_range(&self) -> i32 {
        if self.full_range { 1 } else { 2 }
    }
}
