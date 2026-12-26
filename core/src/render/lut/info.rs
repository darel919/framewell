use super::atlas::NATIVE_ATLAS_PRECISION;
use super::cube::parse_cube_file;
use super::{Lut3d, LutDomain, LutError};

#[derive(Debug, Clone, PartialEq)]
pub struct LutInfo {
    pub size: usize,
    pub atlas_size: usize,
    pub atlas_precision: &'static str,
    pub approximated: bool,
    pub domain: LutDomain,
    pub declared_domain: bool,
}

impl Lut3d {
    pub fn cube_info(text: &str) -> Result<LutInfo, LutError> {
        let file = parse_cube_file(text)?;
        let size = file.lut.size;
        let domain = file.lut.domain;
        let fitted = file.lut.fitted(Self::ATLAS_EDGE_LIMIT);
        Ok(LutInfo {
            size,
            atlas_size: fitted.lut.size,
            atlas_precision: NATIVE_ATLAS_PRECISION,
            approximated: fitted.approximated,
            domain,
            declared_domain: file.domain_declared,
        })
    }
}
