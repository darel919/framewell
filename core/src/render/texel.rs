use super::{Lut3d, Tiling};

const RGBA8_BYTES: usize = 4;
const RGBA16F_BYTES: usize = 8;
const HALF_ONE: u16 = 0x3c00;
const BYTE_ONE: u8 = 255;
const F32_INFINITY_BITS: u32 = 0x7f80_0000;
const F32_HALF_OVERFLOW_BITS: u32 = 0x4780_0000;
const F32_HALF_NORMAL_BITS: u32 = 0x3880_0000;
const F32_HALF_REBIAS_BITS: u32 = 0x3800_0000;
const HALF_INFINITY: u16 = 0x7c00;
const HALF_NAN: u16 = 0x7e00;
const HALF_MANTISSA_SHIFT: u32 = 13;
const HALF_DROPPED_MASK: u32 = 0x1fff;
const HALF_TIE: u32 = 0x1000;
const SUBNORMAL_QUANTA_PER_UNIT: f32 = 16_777_216.0;

pub struct Texels {
    pub width: usize,
    pub height: usize,
    pub rgba8: Vec<u8>,
    pub rgba16f: Vec<u8>,
}

pub fn curve_texels(table: &[f32]) -> Texels {
    pack(table.len(), 1, table.iter().map(|&value| [value; 3]))
}

pub fn lut_texels(lut: &Lut3d) -> Texels {
    let tiling = Tiling::of(lut.size);
    let rgb = lut.tiled_rgb();
    pack(
        tiling.width(),
        tiling.height(),
        rgb.as_chunks::<3>().0.iter().copied(),
    )
}

fn pack(width: usize, height: usize, texels: impl Iterator<Item = [f32; 3]>) -> Texels {
    let count = width * height;
    let mut rgba8 = Vec::with_capacity(count * RGBA8_BYTES);
    let mut rgba16f = Vec::with_capacity(count * RGBA16F_BYTES);
    for rgb in texels {
        for value in rgb.map(unit) {
            rgba8.push(byte_of(value));
            rgba16f.extend_from_slice(&half_of(value).to_le_bytes());
        }
        rgba8.push(BYTE_ONE);
        rgba16f.extend_from_slice(&HALF_ONE.to_le_bytes());
    }
    Texels {
        width,
        height,
        rgba8,
        rgba16f,
    }
}

fn unit(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

fn byte_of(value: f32) -> u8 {
    (value * 255.0 + 0.5) as u8
}

fn half_of(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let magnitude = bits & 0x7fff_ffff;
    if magnitude > F32_INFINITY_BITS {
        return sign | HALF_NAN;
    }
    if magnitude >= F32_HALF_OVERFLOW_BITS {
        return sign | HALF_INFINITY;
    }
    if magnitude < F32_HALF_NORMAL_BITS {
        let quanta = f32::from_bits(magnitude) * SUBNORMAL_QUANTA_PER_UNIT;
        return sign | quanta.round_ties_even() as u16;
    }
    let rebased = magnitude - F32_HALF_REBIAS_BITS;
    let kept = rebased >> HALF_MANTISSA_SHIFT;
    let dropped = rebased & HALF_DROPPED_MASK;
    let round_up = dropped > HALF_TIE || (dropped == HALF_TIE && (kept & 1) == 1);
    sign | (kept + u32::from(round_up)) as u16
}
