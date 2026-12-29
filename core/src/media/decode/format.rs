pub const PCM_16BIT: i32 = 2;
pub const PCM_FLOAT: i32 = 4;

const SHORT_SCALE: f32 = 32_768.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub channels: usize,
    pub rate: u32,
    pub encoding: i32,
}

pub fn samples_from_bytes(bytes: &[u8], encoding: i32) -> Result<Vec<f32>, String> {
    match encoding {
        PCM_FLOAT => Ok(bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|chunk| f32::from_ne_bytes(*chunk))
            .collect()),
        PCM_16BIT => Ok(bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|chunk| f32::from(i16::from_ne_bytes(*chunk)) / SHORT_SCALE)
            .collect()),
        other => Err(format!("Unsupported PCM encoding {other}")),
    }
}
