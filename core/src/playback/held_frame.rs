use crate::interpretation::effective_input;
use crate::model::{Clip, ColourTransfer, Media};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HeldPrecision {
    Sdr8,
    F16,
    Pq,
    Hlg,
}

impl HeldPrecision {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sdr8 => "sdr8",
            Self::F16 => "f16",
            Self::Pq => "pq",
            Self::Hlg => "hlg",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HeldBlock {
    FrameUnavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeldCapture {
    pub precision: HeldPrecision,
    pub source: HeldPrecision,
    pub approximate: bool,
    pub block: Option<HeldBlock>,
}

pub fn capture(source: HeldPrecision, exporting: bool) -> HeldCapture {
    if !exporting {
        return HeldCapture {
            precision: HeldPrecision::Sdr8,
            source,
            approximate: source != HeldPrecision::Sdr8,
            block: None,
        };
    }
    let block = match source {
        HeldPrecision::Pq | HeldPrecision::Hlg => None,
        HeldPrecision::Sdr8 | HeldPrecision::F16 => Some(HeldBlock::FrameUnavailable),
    };
    HeldCapture {
        precision: source,
        source,
        approximate: false,
        block,
    }
}

pub fn source_precision(media: &Media, clip: &Clip) -> HeldPrecision {
    let transfer = effective_input(media, clip).signal.transfer.or_else(|| {
        media.colour.and_then(|colour| match colour.transfer {
            ColourTransfer::Pq => Some(16),
            ColourTransfer::Hlg => Some(18),
            ColourTransfer::Sdr | ColourTransfer::Other => None,
        })
    });
    match transfer {
        Some(16) => HeldPrecision::Pq,
        Some(18) => HeldPrecision::Hlg,
        _ if source_depth(media).is_some_and(|depth| depth > 8) => HeldPrecision::F16,
        _ => HeldPrecision::Sdr8,
    }
}

pub(crate) fn source_depth(media: &Media) -> Option<u8> {
    let evidence = media.colour_evidence.as_deref()?;
    evidence
        .container
        .iter()
        .chain(&evidence.codec)
        .filter_map(|observation| observation.bit_depth)
        .chain(
            evidence
                .android_format
                .iter()
                .filter_map(|observation| observation.bit_depth),
        )
        .chain(
            evidence
                .decoder
                .iter()
                .filter_map(|decoder| decoder.output.bit_depth),
        )
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hdr_exports_keep_source_precision_for_native_redecode() {
        for source in [HeldPrecision::Pq, HeldPrecision::Hlg] {
            let export = capture(source, true);
            assert_eq!(export.block, None);
            assert_eq!(export.precision, source);
        }
        let preview = capture(HeldPrecision::Pq, false);
        assert_eq!(preview.block, None);
        assert_eq!(preview.precision, HeldPrecision::Sdr8);
        assert!(preview.approximate);
    }
}
