use super::luminance::absolute_nits;
use super::signal::Signal;
use crate::color::reference::pq_oetf;

const PQ_NITS: [u32; 7] = [1, 10, 100, 203, 1000, 4000, 10000];
const HLG_PERCENTS: [u32; 4] = [25, 50, 75, 100];
const IRE_TICKS: [u32; 9] = [10, 20, 30, 40, 50, 60, 70, 80, 90];
const LEGAL_BLACK: u32 = 16;
const LEGAL_WHITE: u32 = 235;
const CODE_MAX: f64 = 255.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Marker {
    LegalBlack,
    LegalWhite,
    Ire(u32),
    Nits(u32),
    Percent(u32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub marker: Marker,
    pub code: f64,
    pub nits: Option<f64>,
}

impl Placed {
    pub fn nits_code(self) -> Option<f64> {
        self.nits.map(pq_oetf)
    }
}

impl Marker {
    pub fn name(self) -> &'static str {
        match self {
            Self::LegalBlack => "legalBlack",
            Self::LegalWhite => "legalWhite",
            Self::Ire(_) => "ire",
            Self::Nits(_) => "nits",
            Self::Percent(_) => "percent",
        }
    }

    pub fn value(self) -> u32 {
        match self {
            Self::LegalBlack => LEGAL_BLACK,
            Self::LegalWhite => LEGAL_WHITE,
            Self::Ire(value) | Self::Nits(value) | Self::Percent(value) => value,
        }
    }
}

pub fn markers(signal: Signal) -> Vec<Placed> {
    match signal {
        Signal::Sdr => sdr_markers(),
        Signal::Hlg => HLG_PERCENTS
            .iter()
            .map(|&percent| hlg_marker(percent))
            .collect(),
        Signal::Pq => PQ_NITS.iter().map(|&nits| pq_marker(nits)).collect(),
    }
}

pub fn sdr_ire_code(ire: u32) -> f64 {
    let span = f64::from(LEGAL_WHITE - LEGAL_BLACK);
    (f64::from(LEGAL_BLACK) + span * f64::from(ire) / 100.0) / CODE_MAX
}

fn sdr_markers() -> Vec<Placed> {
    let legal = [(Marker::LegalBlack, 0), (Marker::LegalWhite, 100)].map(|(marker, ire)| Placed {
        marker,
        code: sdr_ire_code(ire),
        nits: None,
    });
    let ticks = IRE_TICKS.iter().map(|&ire| Placed {
        marker: Marker::Ire(ire),
        code: sdr_ire_code(ire),
        nits: None,
    });
    legal.into_iter().chain(ticks).collect()
}

fn pq_marker(nits: u32) -> Placed {
    Placed {
        marker: Marker::Nits(nits),
        code: pq_oetf(f64::from(nits)),
        nits: Some(f64::from(nits)),
    }
}

fn hlg_marker(percent: u32) -> Placed {
    let code = f64::from(percent) / 100.0;
    Placed {
        marker: Marker::Percent(percent),
        code,
        nits: absolute_nits([code; 3], Signal::Hlg),
    }
}
