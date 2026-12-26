pub const BINS: usize = 1024;
pub const DISPLAY: usize = 256;
pub const REDUCE: usize = BINS / DISPLAY;

const TOP: f64 = (BINS - 1) as f64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    Inside(usize),
    Under,
    Over,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Excursion {
    pub under: u32,
    pub over: u32,
}

impl Reading {
    pub fn of(value: f64) -> Self {
        if value < 0.0 {
            Self::Under
        } else if value > 1.0 {
            Self::Over
        } else {
            Self::Inside(bin_of(value))
        }
    }

    pub fn bin(self) -> usize {
        match self {
            Self::Inside(bin) => bin,
            Self::Under => 0,
            Self::Over => BINS - 1,
        }
    }

    pub fn tally(self, excursion: &mut Excursion) {
        match self {
            Self::Inside(_) => {}
            Self::Under => excursion.under += 1,
            Self::Over => excursion.over += 1,
        }
    }
}

pub fn bin_of(value: f64) -> usize {
    (value.clamp(0.0, 1.0) * TOP).round() as usize
}

pub fn display_of(bin: usize) -> usize {
    bin / REDUCE
}

pub fn bump(cells: &mut [u32], index: usize) {
    if let Some(cell) = cells.get_mut(index) {
        *cell += 1;
    }
}
