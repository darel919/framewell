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
}
