mod apply;
mod cube;
mod error;

pub use cube::parse_cube;
pub use error::LutError;

const MIN_SIZE: usize = 2;
const MAX_SIZE: usize = 65;
const MAX_CUBE_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct Lut3d {
    pub size: usize,
    pub rgb: Vec<f32>,
}
