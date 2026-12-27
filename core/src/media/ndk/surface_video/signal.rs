use super::super::format::{Key, MediaFormat};
use super::super::yuv_signal::Matrix;
use super::reader::Crop;
use crate::color::hdr::Hdr;
use crate::model::{ColourStandard, ColourTags, ColourTransfer};

#[derive(Clone, Copy)]
pub struct Signal {
    pub crop: Crop,
    pub rotation: i32,
    pub depth: u8,
    pub matrix: Matrix,
    pub tags: ColourTags,
}

impl Signal {
    pub fn read(
        format: &MediaFormat,
        track: &MediaFormat,
        depth: u8,
        hdr: Option<Hdr>,
        rotation: i32,
    ) -> Result<Self, String> {
        let get = |key| format.get_i32(key).or_else(|| track.get_i32(key));
        let (standard, transfer) = if hdr.is_some() {
            (
                format.get_i32(Key::ColorStandard),
                format.get_i32(Key::ColorTransfer),
            )
        } else {
            (get(Key::ColorStandard), get(Key::ColorTransfer))
        };
        let range = get(Key::ColorRange);
        let (gamut, transfer) = match (hdr, standard, transfer, depth) {
            (Some(Hdr::Pq), Some(6), Some(6), 10) => (ColourStandard::Bt2020, ColourTransfer::Pq),
            (Some(Hdr::Hlg), Some(6), Some(7), 10) => (ColourStandard::Bt2020, ColourTransfer::Hlg),
            (None, _, Some(3), 8 | 10) => (ColourStandard::Bt709, ColourTransfer::Sdr),
            _ => return Err("The GPU decoder did not confirm the required colour transfer".into()),
        };
        if !matches!(standard, Some(1 | 2 | 4 | 6)) || !matches!(range, Some(1 | 2)) {
            return Err("The GPU decoder did not confirm its colour matrix and range".into());
        }
        let width = format
            .get_i32(Key::Width)
            .ok_or("Missing GPU frame width")?;
        let height = format
            .get_i32(Key::Height)
            .ok_or("Missing GPU frame height")?;
        if !(1..=16384).contains(&width) || !(1..=16384).contains(&height) {
            return Err("GPU decoder dimensions exceed engine limits".into());
        }
        let [left, top, right, bottom] = format.crop(width, height);
        if left < 0
            || top < 0
            || right < left
            || bottom < top
            || right >= width
            || bottom >= height
            || !matches!(rotation, 0 | 90 | 180 | 270)
        {
            return Err("Invalid GPU frame crop or rotation".into());
        }
        Ok(Self {
            crop: Crop {
                left,
                top,
                right: right + 1,
                bottom: bottom + 1,
            },
            rotation,
            depth,
            matrix: Matrix::new(standard, range, depth == 10),
            tags: ColourTags {
                standard: gamut,
                transfer,
            },
        })
    }
}
