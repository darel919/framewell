use super::{Master, OutputPath};
use crate::color::rec709::srgb_eotf;
use serde::{Deserialize, Serialize};

const LEVELS: usize = 256;
const BT1886_GAMMA: f64 = 2.4;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SdrViewing {
    #[default]
    Reference,
    Srgb,
}

impl SdrViewing {
    #[cfg(target_os = "android")]
    pub fn from_request(request: i32) -> Option<Self> {
        match request {
            0 => Some(Self::Reference),
            1 => Some(Self::Srgb),
            _ => None,
        }
    }

    pub fn table(self) -> [u8; LEVELS] {
        std::array::from_fn(|code| {
            let value = code as f64 / (LEVELS - 1) as f64;
            let shown = match self {
                Self::Reference => value,
                Self::Srgb => srgb_eotf(value).max(0.0).powf(1.0 / BT1886_GAMMA),
            };
            (shown * (LEVELS - 1) as f64).round().clamp(0.0, 255.0) as u8
        })
    }

    pub fn apply_argb(self, pixels: &mut [i32]) {
        if self == Self::Reference {
            return;
        }
        let table = self.table();
        for pixel in pixels.iter_mut() {
            let word = *pixel as u32;
            let channel = |shift: u32| {
                let code = ((word >> shift) & 0xFF) as usize;
                table.get(code).copied().map_or(0, u32::from)
            };
            let colour = (channel(16) << 16) | (channel(8) << 8) | channel(0);
            *pixel = ((word & 0xFF00_0000) | colour) as i32;
        }
    }
}

pub fn effective(
    requested: SdrViewing,
    master: Master,
    path: OutputPath,
    gpu_draw: bool,
) -> SdrViewing {
    match requested {
        SdrViewing::Srgb if master == Master::Sdr && path == OutputPath::Sdr && gpu_draw => {
            SdrViewing::Srgb
        }
        _ => SdrViewing::Reference,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_viewing_is_the_identity_and_srgb_viewing_lifts_the_shadows_on_a_bt1886_display() {
        let reference = SdrViewing::Reference.table();
        assert!(
            reference
                .iter()
                .enumerate()
                .all(|(code, &shown)| usize::from(shown) == code)
        );
        let srgb = SdrViewing::Srgb.table();
        assert_eq!(srgb[0], 0);
        assert_eq!(srgb[255], 255);
        assert!(srgb[128] > 128);
        assert!(srgb.windows(2).all(|pair| pair[0] <= pair[1]));
    }

    #[test]
    fn only_an_sdr_gpu_output_can_show_the_srgb_simulation() {
        assert_eq!(
            effective(SdrViewing::Srgb, Master::Sdr, OutputPath::Sdr, true),
            SdrViewing::Srgb
        );
        assert_eq!(
            effective(SdrViewing::Srgb, Master::Sdr, OutputPath::Sdr, false),
            SdrViewing::Reference
        );
        assert_eq!(
            effective(SdrViewing::Srgb, Master::Pq, OutputPath::PqInSdr, true),
            SdrViewing::Reference
        );
        assert_eq!(
            effective(SdrViewing::Srgb, Master::Sdr, OutputPath::Unavailable, true),
            SdrViewing::Reference
        );
    }

    #[test]
    fn applying_the_table_keeps_alpha_and_moves_only_the_colour_channels() {
        let mut pixels = [0xFF80_8080u32 as i32, 0x0000_0000];
        SdrViewing::Srgb.apply_argb(&mut pixels);
        let [lifted, black] = pixels;
        assert_eq!(lifted as u32 >> 24, 0xFF);
        assert_ne!(lifted as u32 & 0x00FF_FFFF, 0x0080_8080);
        assert_eq!(black, 0);
    }
}
