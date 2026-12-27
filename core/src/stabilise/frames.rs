use crate::base64;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameInput {
    pub time_us: i64,
    #[serde(default)]
    pub source_us: Option<i64>,
    pub width: usize,
    pub height: usize,
    pub argb: String,
}

#[derive(Debug)]
pub struct Luma {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

pub fn decode(frame: &FrameInput) -> Result<Luma, String> {
    let bytes = base64::decode(&frame.argb)?;
    let expected = frame.width.saturating_mul(frame.height).saturating_mul(4);
    if bytes.len() != expected {
        return Err(format!(
            "frame at {} us holds {} bytes, expected {expected}",
            frame.time_us,
            bytes.len()
        ));
    }
    let pixels = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|pixel| luma(u32::from_le_bytes(*pixel)))
        .collect();
    Ok(Luma {
        width: frame.width,
        height: frame.height,
        pixels,
    })
}

fn luma(argb: u32) -> u8 {
    let [blue, green, red, _] = argb.to_le_bytes();
    let weighted = 77 * u32::from(red) + 150 * u32::from(green) + 29 * u32::from(blue);
    (weighted >> 8) as u8
}
