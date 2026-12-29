use super::pluge;
use super::raster::{HEIGHT, PICTURE, SIDE_PANEL};
use super::signal::{self, FULL_CODE};
use super::strip::Strip;

const TOP_ROW_END: i32 = HEIGHT * 7 / 12;
const CHROMA_ROW_END: i32 = HEIGHT * 8 / 12;
const RAMP_ROW_END: i32 = HEIGHT * 9 / 12;
const PICTURE_END: i32 = SIDE_PANEL + PICTURE;

pub struct ColorBarPattern {
    level: i32,
    top_row: Strip,
    pluge: Strip,
}

impl ColorBarPattern {
    pub fn new(level_percent: i32) -> Self {
        let level = signal::percent_code(level_percent);
        let side_gray = signal::gray_percent(40);
        let top_row = Strip::new(&[
            (SIDE_PANEL, side_gray),
            (205, signal::scaled(level, 1, 1, 1)),
            (206, signal::scaled(level, 1, 1, 0)),
            (206, signal::scaled(level, 0, 1, 1)),
            (205, signal::scaled(level, 0, 1, 0)),
            (206, signal::scaled(level, 1, 0, 1)),
            (206, signal::scaled(level, 1, 0, 0)),
            (206, signal::scaled(level, 0, 0, 1)),
            (SIDE_PANEL, side_gray),
        ]);
        Self {
            level,
            top_row,
            pluge: pluge::strip(),
        }
    }

    pub fn argb_at(&self, x: i32, y: i32) -> u32 {
        if y < TOP_ROW_END {
            self.top_row.color_at(x)
        } else if y < CHROMA_ROW_END {
            chroma_row_at(self.level, x)
        } else if y < RAMP_ROW_END {
            ramp_row_at(x)
        } else {
            self.pluge.color_at(x)
        }
    }
}

fn chroma_row_at(level: i32, x: i32) -> u32 {
    if x < SIDE_PANEL {
        signal::scaled(FULL_CODE, 0, 1, 1)
    } else if x >= PICTURE_END {
        signal::scaled(FULL_CODE, 0, 0, 1)
    } else {
        signal::gray(level)
    }
}

fn ramp_row_at(x: i32) -> u32 {
    if x < SIDE_PANEL {
        signal::scaled(FULL_CODE, 1, 1, 0)
    } else if x >= PICTURE_END {
        signal::scaled(FULL_CODE, 1, 0, 0)
    } else {
        signal::gray(signal::ramp(x, SIDE_PANEL, PICTURE_END))
    }
}
