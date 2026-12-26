use crate::color::reference::SignalMatrix;
use crate::model::ColourTransfer;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Signal {
    Sdr,
    Hlg,
    Pq,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Depth {
    Eight,
    Ten,
}

impl Signal {
    pub fn name(self) -> &'static str {
        match self {
            Self::Sdr => "sdr",
            Self::Hlg => "hlg",
            Self::Pq => "pq",
        }
    }

    pub fn code(self) -> i32 {
        match self {
            Self::Sdr => 0,
            Self::Hlg => 1,
            Self::Pq => 2,
        }
    }

    pub fn matrix(self) -> SignalMatrix {
        match self {
            Self::Sdr => SignalMatrix::Bt709,
            Self::Hlg | Self::Pq => SignalMatrix::Bt2020Ncl,
        }
    }

    pub fn gamut(self) -> &'static str {
        match self {
            Self::Sdr => "rec709",
            Self::Hlg | Self::Pq => "bt2020",
        }
    }

    pub fn transfer(self) -> ColourTransfer {
        match self {
            Self::Sdr => ColourTransfer::Sdr,
            Self::Hlg => ColourTransfer::Hlg,
            Self::Pq => ColourTransfer::Pq,
        }
    }
}

impl Depth {
    pub fn bits(self) -> i32 {
        match self {
            Self::Eight => 8,
            Self::Ten => 10,
        }
    }
}
