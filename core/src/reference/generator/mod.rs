mod color_bars;
mod pluge;
mod raster;
mod signal;
mod strip;
#[cfg(test)]
mod tests;

use crate::model::{Generator, GeneratorPattern};
use color_bars::ColorBarPattern;
use strip::Strip;

const PATTERN_REVISION: u32 = 2;

enum Pattern {
    Bars(ColorBarPattern),
    GrayRamp,
    Pluge(Strip),
    Solid(u32),
}

impl Pattern {
    fn of(generator: &Generator) -> Self {
        match generator.pattern {
            GeneratorPattern::ColorBars75 => Self::Bars(ColorBarPattern::new(75)),
            GeneratorPattern::ColorBars100 => Self::Bars(ColorBarPattern::new(100)),
            GeneratorPattern::GrayRamp => Self::GrayRamp,
            GeneratorPattern::Pluge => Self::Pluge(pluge::strip()),
            GeneratorPattern::Solid => Self::Solid(signal::opaque_rgb(generator.color_argb)),
        }
    }

    fn argb_at(&self, x: i32, y: i32, width: i32, height: i32) -> u32 {
        match self {
            Self::Bars(bars) => bars.argb_at(
                raster::reference_x(x, width),
                raster::reference_y(y, height),
            ),
            Self::GrayRamp => signal::gray(signal::ramp(x, 0, width)),
            Self::Pluge(strip) => strip.color_at(raster::reference_x(x, width)),
            Self::Solid(color) => *color,
        }
    }
}

pub fn image(generator: &Generator, width: i32, height: i32) -> Vec<u32> {
    let pattern = Pattern::of(generator);
    let pattern = &pattern;
    (0..height)
        .flat_map(move |y| (0..width).map(move |x| pattern.argb_at(x, y, width, height)))
        .collect()
}

pub fn argb_at(generator: &Generator, x: i32, y: i32, width: i32, height: i32) -> u32 {
    Pattern::of(generator).argb_at(x, y, width, height)
}

pub fn cache_name(generator: &Generator, width: i32, height: i32) -> String {
    format!(
        "generator-v{}-{}-{width}x{height}",
        PATTERN_REVISION,
        pattern_key(generator)
    )
}

fn pattern_key(generator: &Generator) -> String {
    match generator.pattern {
        GeneratorPattern::ColorBars75 => "colorBars75".to_owned(),
        GeneratorPattern::ColorBars100 => "colorBars100".to_owned(),
        GeneratorPattern::GrayRamp => "grayRamp".to_owned(),
        GeneratorPattern::Pluge => "pluge".to_owned(),
        GeneratorPattern::Solid => format!("solid-{:08x}", generator.color_argb),
    }
}
