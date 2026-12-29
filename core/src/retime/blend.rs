use crate::model::{Rate, Us};

const MICROS_PER_SECOND: i128 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameBlend {
    pub lower: i64,
    pub upper: i64,
    pub upper_weight: f32,
}

impl FrameBlend {
    fn exact(frame: i64) -> Self {
        Self {
            lower: frame,
            upper: frame,
            upper_weight: 0.0,
        }
    }
}

pub fn frame_blend(source_us: Us, rate: Rate, last_frame: i64) -> FrameBlend {
    let (num, den) = rate.parts();
    let last = last_frame.max(0);
    let scaled = i128::from(source_us.max(0)) * i128::from(num);
    let unit = i128::from(den) * MICROS_PER_SECOND;
    let whole = i64::try_from(scaled / unit).unwrap_or(i64::MAX);
    if whole >= last {
        return FrameBlend::exact(last);
    }
    let remainder = scaled % unit;
    if remainder == 0 {
        return FrameBlend::exact(whole);
    }
    FrameBlend {
        lower: whole,
        upper: whole + 1,
        upper_weight: (remainder as f64 / unit as f64) as f32,
    }
}

pub fn blend_wanted(smooth_retime: bool, speed: f32, ramping: bool) -> bool {
    smooth_retime && (speed < 1.0 || ramping)
}
