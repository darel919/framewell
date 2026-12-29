use super::layer::Domain;
use crate::color::gamut::{Rgb, apply, display_p3_to_rec709};
use crate::color::master::{
    Contributor, Master, SDR_WHITE_NITS, exposed_hdr_nits, hdr_to_sdr_unfitted, highlight_knee,
    luma_2020,
};
use crate::color::rec709::srgb_eotf;
use crate::color::transfer_constants::DIFFUSE_WHITE_NITS;
use crate::model::PreMapping;

#[derive(Clone, Copy, Default)]
pub(crate) struct InputWarnings {
    pub excursion: bool,
    pub mapped: bool,
    pub gamut: bool,
}

impl InputWarnings {
    pub(super) fn composite(&mut self, over: Self, alpha: f32, replaces: bool) {
        if replaces && alpha >= 1.0 {
            *self = Self::default();
        }
        self.excursion |= over.excursion;
        self.mapped |= over.mapped;
        self.gamut |= over.gamut;
    }
}

pub(super) fn inspect(
    domain: Domain,
    contributor: Contributor,
    source: [f32; 3],
    input: [f32; 3],
    pre: PreMapping,
) -> InputWarnings {
    if contributor == Contributor::Composite {
        return InputWarnings::default();
    }
    let mut warnings = InputWarnings {
        excursion: outside(source.map(f64::from), 1.0),
        ..Default::default()
    };
    if domain == Domain::Mastered(Master::Sdr) && contributor.is_hdr() {
        let nits = exposed_hdr_nits(contributor, input, pre);
        let knee = highlight_knee(pre.highlight_recovery);
        warnings.mapped = luma_2020(nits) > knee * DIFFUSE_WHITE_NITS;
        warnings.gamut = outside(hdr_to_sdr_unfitted(nits, knee).0, SDR_WHITE_NITS);
    }
    if matches!(domain, Domain::Display | Domain::Mastered(Master::Sdr))
        && contributor == Contributor::DisplayP3
    {
        warnings.gamut = outside(
            apply(
                display_p3_to_rec709(),
                input.map(|v| srgb_eotf(f64::from(v))),
            ),
            1.0,
        );
    }
    warnings
}

pub(crate) fn outside(rgb: Rgb, high: f64) -> bool {
    const EPSILON: f64 = 1e-5;
    rgb.into_iter()
        .any(|v| !(-EPSILON..=high + EPSILON).contains(&v))
}
