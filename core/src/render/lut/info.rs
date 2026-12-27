use super::atlas::NATIVE_ATLAS_PRECISION;
use super::cube::parse_cube_file;
use super::{Lut3d, LutDomain, LutError};

#[derive(Debug, Clone, PartialEq)]
pub struct LutInfo {
    pub size: usize,
    pub atlas_precision: &'static str,
    pub domain: LutDomain,
    pub declared_domain: bool,
}

impl Lut3d {
    pub fn cube_info(text: &str) -> Result<LutInfo, LutError> {
        let file = parse_cube_file(text)?;
        Ok(LutInfo {
            size: file.lut.size,
            atlas_precision: NATIVE_ATLAS_PRECISION,
            domain: file.lut.domain,
            declared_domain: file.domain_declared,
        })
    }
}
