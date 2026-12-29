use super::lut::MAX_BANKS;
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
    pack(table.len(), 1, table.iter().map(|&value| [unit(value); 3]))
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

pub(crate) fn lut_texture_banks(lut: &Lut3d, limit: usize) -> Result<Vec<Texels>, String> {
    let capacity = limit
        .checked_mul(limit)
        .filter(|&capacity| capacity != 0)
        .ok_or("Invalid GLES texture limit")?;
    let entries = lut.rgb.as_chunks::<3>().0;
    if entries.len().div_ceil(capacity) > MAX_BANKS {
        return Err("The complete LUT exceeds the available GLES texture banks".into());
    }
    Ok(entries
        .chunks(capacity)
        .map(|page| {
            let height = page.len().div_ceil(limit);
            let padding = std::iter::repeat_n([0.0; 3], limit * height - page.len());
            pack(limit, height, page.iter().copied().chain(padding))
        })
        .collect())
}

fn pack(width: usize, height: usize, texels: impl Iterator<Item = [f32; 3]>) -> Texels {
    let count = width * height;
    let mut rgba8 = Vec::with_capacity(count * RGBA8_BYTES);
    let mut rgba16f = Vec::with_capacity(count * RGBA16F_BYTES);
    for rgb in texels {
        for value in rgb {
            rgba8.push(byte_of(unit(value)));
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

#[cfg(test)]
#[test]
fn oversized_atlases_keep_every_entry_and_signed_half_float_values() {
    for size in [17, 33, 65] {
        let count = size * size * size;
        let mut rgb = vec![0.0; count * 3];
        let offset = (count - 1) * 3;
        rgb[offset..].copy_from_slice(&[-0.25, 0.5, 2.0]);
        let lut = Lut3d {
            size,
            rgb,
            domain: crate::render::LutDomain::UNIT,
        };
        let edge = 256;
        let pages = lut_texture_banks(&lut, edge).expect("available texture banks");
        assert_eq!(pages.len(), count.div_ceil(edge * edge));
        let page = pages.last().expect("last bank");
        let texel = (count - 1) % (edge * edge);
        let bytes = &page.rgba16f[texel * RGBA16F_BYTES..(texel + 1) * RGBA16F_BYTES];
        assert_eq!(bytes, [0, 0xb4, 0, 0x38, 0, 0x40, 0, 0x3c]);
    }
}
