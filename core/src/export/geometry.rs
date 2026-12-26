use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub width: i64,
    pub height: i64,
}

#[derive(Debug, Clone, Copy)]
pub struct Preset {
    pub short_edge: i64,
    pub exact: bool,
    pub delivery_target: bool,
}

const PORTRAIT: Size = Size {
    width: 9,
    height: 16,
};

pub fn height_limit(source: Size, short_edge: i64) -> i64 {
    let short_side = source.width.min(source.height).max(1);
    (source.height * short_edge + short_side / 2) / short_side
}

pub fn output_size(source: Size, preset: Preset) -> Option<Size> {
    if !fits(source, preset) {
        return None;
    }
    Some(scaled_to_height(
        source,
        Some(height_limit(source, preset.short_edge)),
    ))
}

pub fn scaled_to_height(source: Size, limit: Option<i64>) -> Size {
    let scale = match limit {
        Some(limit) if limit < source.height => limit as f64 / source.height as f64,
        _ => 1.0,
    };
    Size {
        width: even_at_least_two(source.width as f64 * scale),
        height: even_at_least_two(source.height as f64 * scale),
    }
}

fn fits(source: Size, preset: Preset) -> bool {
    if !preset.exact {
        return true;
    }
    if source.width.min(source.height) < preset.short_edge {
        return false;
    }
    !preset.delivery_target || source.width * PORTRAIT.height == source.height * PORTRAIT.width
}

fn even_at_least_two(value: f64) -> i64 {
    ((value / 2.0).round() as i64 * 2).max(2)
}
