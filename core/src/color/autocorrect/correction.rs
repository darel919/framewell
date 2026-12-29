use super::levels::Levels;
use super::pixel::Rgb;
use crate::model::AutoCorrection;

pub fn correction_of(balance: Rgb, levels: &Levels) -> AutoCorrection {
    let black = levels.black;
    let span = levels.white - black;
    AutoCorrection {
        lift: balance.map(|channel| -black / (channel - black)),
        gamma: [levels.gamma; 3],
        gain: balance.map(|channel| (channel - black) / span),
    }
}

pub fn scaled(correction: AutoCorrection, strength: f32) -> AutoCorrection {
    let amount = strength.clamp(0.0, 1.0);
    AutoCorrection {
        lift: correction.lift.map(|lift| lift * amount),
        gamma: correction.gamma.map(|gamma| 1.0 + (gamma - 1.0) * amount),
        gain: correction.gain.map(|gain| 1.0 + (gain - 1.0) * amount),
    }
}
