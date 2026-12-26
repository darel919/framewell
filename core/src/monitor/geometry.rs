use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub pixel_width: u32,
    pub pixel_height: u32,
    pub quarter_turns: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Viewport {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub fn fit(picture: Picture, width: u32, height: u32) -> Option<Viewport> {
    let mut x = u128::from(picture.width) * u128::from(picture.pixel_width);
    let mut y = u128::from(picture.height) * u128::from(picture.pixel_height);
    if picture.quarter_turns % 2 == 1 {
        std::mem::swap(&mut x, &mut y);
    }
    if x == 0 || y == 0 || width == 0 || height == 0 {
        return None;
    }
    let w = u128::from(width);
    let h = u128::from(height);
    let (fit_w, fit_h) = if w * y <= h * x {
        (width, ((w * y + x / 2) / x).max(1) as u32)
    } else {
        (((h * x + y / 2) / y).max(1) as u32, height)
    };
    Some(Viewport {
        x: (width - fit_w) / 2,
        y: (height - fit_h) / 2,
        width: fit_w,
        height: fit_h,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_portrait_landscape_and_rotated_anamorphic_pictures() {
        let portrait = Picture {
            width: 1080,
            height: 1920,
            pixel_width: 1,
            pixel_height: 1,
            quarter_turns: 0,
        };
        assert_eq!(
            fit(portrait, 1920, 1080),
            Some(Viewport {
                x: 656,
                y: 0,
                width: 608,
                height: 1080,
            })
        );
        assert_eq!(
            fit(
                Picture {
                    quarter_turns: 1,
                    ..portrait
                },
                1080,
                1920
            ),
            Some(Viewport {
                x: 0,
                y: 656,
                width: 1080,
                height: 608
            })
        );
        let anamorphic = Picture {
            width: 720,
            height: 576,
            pixel_width: 64,
            pixel_height: 45,
            quarter_turns: 1,
        };
        assert_eq!(fit(anamorphic, 1920, 1080), fit(portrait, 1920, 1080));
    }
}
