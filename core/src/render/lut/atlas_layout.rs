use super::Tiling;
use std::fmt;

pub const MAX_BANKS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtlasLayout {
    Tiled(Tiling),
    Banked { width: usize, banks: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtlasUnavailable {
    NoTextureLimit,
    TooManyBanks { banks: usize, available: usize },
    VolumeTooLarge { edge: usize, limit: usize },
}

impl fmt::Display for AtlasUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTextureLimit => write!(f, "the device reported no usable texture size limit"),
            Self::TooManyBanks { banks, available } => write!(
                f,
                "the LUT needs {banks} texture banks at the device limit, but only {available} are allowed"
            ),
            Self::VolumeTooLarge { edge, limit } => write!(
                f,
                "the LUT needs a {edge}×{edge}×{edge} 3D texture, but the device allows {limit} texels per edge"
            ),
        }
    }
}

impl std::error::Error for AtlasUnavailable {}

pub fn plan_atlas(size: usize, limit: usize) -> Result<AtlasLayout, AtlasUnavailable> {
    if limit == 0 {
        return Err(AtlasUnavailable::NoTextureLimit);
    }
    let tiling = Tiling::of(size);
    if tiling.width().max(tiling.height()) <= limit {
        return Ok(AtlasLayout::Tiled(tiling));
    }
    let entries = size.saturating_mul(size).saturating_mul(size);
    let banks = entries.div_ceil(limit.saturating_mul(limit));
    if banks > MAX_BANKS {
        return Err(AtlasUnavailable::TooManyBanks {
            banks,
            available: MAX_BANKS,
        });
    }
    Ok(AtlasLayout::Banked {
        width: limit,
        banks,
    })
}
