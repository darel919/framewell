mod balance;
mod basis;
mod clipping;
mod correction;
mod histogram;
mod levels;
mod pixel;
mod support;
#[cfg(test)]
mod tests_basis;

pub use basis::Basis;
pub use correction::scaled;
pub use support::analysis_support;

use crate::model::AutoCorrection;
use balance::gray_world;
use correction::correction_of;
use histogram::LumaHistogram;
use levels::solve;
use serde::Serialize;
use std::collections::BTreeSet;

const SIGNAL_PERCENTILE: f32 = 0.99;
const MIN_SIGNAL: f32 = 0.02;
const LOW_LIGHT_MEDIAN: f32 = 0.2;
const CLIPPED_FRACTION: f32 = 0.01;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Outcome {
    NoFrames,
    NoSignal,
    Corrected {
        correction: AutoCorrection,
        warnings: BTreeSet<Warning>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Warning {
    LowLight,
    Clipping,
}

pub fn analyze_from(basis: Basis, frames: &[Vec<u32>]) -> Result<Outcome, String> {
    basis::check(basis)?;
    Ok(analyze(frames))
}

pub fn analyze(frames: &[Vec<u32>]) -> Outcome {
    if frames.is_empty() {
        return Outcome::NoFrames;
    }
    let balance = gray_world(frames);
    let Some(histogram) = LumaHistogram::balanced(frames, balance) else {
        return Outcome::NoSignal;
    };
    if histogram.percentile(SIGNAL_PERCENTILE) < MIN_SIGNAL {
        return Outcome::NoSignal;
    }
    let levels = solve(&histogram);
    Outcome::Corrected {
        correction: correction_of(balance, &levels),
        warnings: warnings_of(&histogram, frames),
    }
}

fn warnings_of(histogram: &LumaHistogram, frames: &[Vec<u32>]) -> BTreeSet<Warning> {
    let mut warnings = BTreeSet::new();
    if histogram.median() < LOW_LIGHT_MEDIAN {
        warnings.insert(Warning::LowLight);
    }
    if clipping::fraction(frames) > CLIPPED_FRACTION {
        warnings.insert(Warning::Clipping);
    }
    warnings
}
