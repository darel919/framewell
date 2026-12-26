use super::cube::parse_cube_file;
use super::{Lut3d, LutDomain, LutError, MIN_SIZE};

const STANDARD_FALLBACKS: [usize; 4] = [33, 17, 9, 5];
pub const NATIVE_ATLAS_PRECISION: &str = "float32";

pub struct FittedLut {
    pub lut: Lut3d,
    pub approximated: bool,
}

impl Lut3d {
    pub const ATLAS_EDGE_LIMIT: usize = 4096;

    pub fn parse_for_atlas(text: &str) -> Result<FittedLut, LutError> {
        let lut = parse_cube_file(text)?.lut;
        let unit = if lut.domain == LutDomain::UNIT {
            lut
        } else {
            lut.resampled(lut.size, LutDomain::UNIT)
        };
        Ok(unit.for_atlas())
    }

    pub fn for_atlas(self) -> FittedLut {
        self.fitted(Self::ATLAS_EDGE_LIMIT)
    }

    pub fn fitted(self, edge_limit: usize) -> FittedLut {
        if atlas_fits(self.size, edge_limit) {
            return FittedLut {
                lut: self,
                approximated: false,
            };
        }
        let size = STANDARD_FALLBACKS
            .into_iter()
            .find(|&size| size < self.size && atlas_fits(size, edge_limit))
            .unwrap_or(MIN_SIZE);
        FittedLut {
            lut: self.resampled(size, self.domain),
            approximated: true,
        }
    }
}

fn atlas_fits(size: usize, edge_limit: usize) -> bool {
    size <= edge_limit
        && size
            .checked_mul(size)
            .is_some_and(|height| height <= edge_limit)
}
