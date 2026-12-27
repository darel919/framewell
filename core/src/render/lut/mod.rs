mod apply;
mod atlas;
mod atlas_layout;
mod cube;
mod domain;
mod error;
mod info;

pub use atlas::Tiling;
pub use atlas_layout::{AtlasLayout, AtlasUnavailable, MAX_BANKS, plan_atlas, single_texture};
pub use cube::{parse_cube, parse_cube as parse_cube_with_domain};
pub use domain::LutDomain;
pub use error::LutError;

const MIN_SIZE: usize = 2;
const MAX_SIZE: usize = 65;
const MAX_CUBE_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct Lut3d {
    pub size: usize,
    pub rgb: Vec<f32>,
    pub domain: LutDomain,
}
