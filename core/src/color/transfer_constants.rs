pub const HLG_SYSTEM_GAMMA: f64 = 1.2;
pub const HLG_A: f64 = 0.178_832_77;
pub const HLG_B: f64 = 0.284_668_92;
pub const HLG_C: f64 = 0.559_910_73;
pub const PQ_M1: f64 = 2610.0 / 16384.0;
pub const PQ_M2: f64 = 2523.0 / 32.0;
pub const PQ_C1: f64 = 3424.0 / 4096.0;
pub const PQ_C2: f64 = 2413.0 / 128.0;
pub const PQ_C3: f64 = 2392.0 / 128.0;
pub const LINEAR_SEGMENT_END: f64 = 0.018;
pub const LINEAR_SLOPE: f64 = 4.5;
pub const POWER: f64 = 0.45;
pub const SCALE: f64 = 1.099;
pub const OFFSET: f64 = 0.099;
pub const WORKING_WHITE_NITS: f64 = 1000.0;
pub const SDR_WHITE_NITS: f64 = 100.0;
pub const DIFFUSE_WHITE_NITS: f64 = 203.0;
pub const PEAK_NITS: f64 = 1000.0;
pub const HLG_KNEE_NITS: f64 = 750.0;
pub const PQ_PEAK_NITS: f64 = 10_000.0;
pub const V2_DEFAULT_KNEE: f64 = 0.9;
pub const LUMA_2020: [f64; 3] = [0.2627, 0.6780, 0.0593];
pub const SRGB_THRESHOLD: f64 = 0.04045;
pub const SRGB_SLOPE: f64 = 12.92;
pub const SRGB_OFFSET: f64 = 0.055;
pub const SRGB_SCALE: f64 = 1.055;
pub const SRGB_POWER: f64 = 2.4;

pub fn pq_extension_slope() -> f64 {
    PQ_PEAK_NITS / PQ_M1 / PQ_M2 * (1.0 / (1.0 - PQ_C1) + PQ_C3 / (PQ_C2 - PQ_C3))
}

pub fn hlg_extension_slope() -> f64 {
    ((1.0 - HLG_C) / HLG_A).exp() / (12.0 * HLG_A)
}
