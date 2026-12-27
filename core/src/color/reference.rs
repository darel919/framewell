pub type Rgb = [f64; 3];
pub type MatrixRows = [[f64; 3]; 3];

pub const D65_WHITE: [f64; 2] = [0.3127, 0.3290];
pub const BT709_LUMA: [f64; 3] = [0.2126, 0.7152, 0.0722];
pub const BT2020_NCL_LUMA: [f64; 3] = [0.2627, 0.6780, 0.0593];
pub const HDR_TO_SDR_V1_REFERENCE_WHITE_NITS: f64 = 203.0;
pub const HDR_TO_SDR_V1_HLG_PEAK_NITS: f64 = 1000.0;
pub const HDR_TO_SDR_V1_HLG_SYSTEM_GAMMA: f64 = 1.2;
pub const HDR_TO_SDR_V1_PQ_PEAK_NITS: f64 = 10_000.0;
pub const HDR_TO_SDR_V1_ROLL_OFF_START: f64 = 0.8;

const BT2020_TO_BT709_ROWS: MatrixRows = [
    [1.660491002108434, -0.587641138788550, -0.072849863319884],
    [-0.124550474521591, 1.13289989712596, -0.008349422604369],
    [-0.018150763354905, -0.100578898008007, 1.118729661362912],
];

const BT709_TO_BT2020_ROWS: MatrixRows = [
    [0.627403895934699, 0.329283038377883, 0.043313065687418],
    [0.069097289358232, 0.919540395075459, 0.011362315566309],
    [0.016391438875150, 0.088013307877226, 0.895595253247624],
];

const PQ_M1: f64 = 2610.0 / 16384.0;
const PQ_M2: f64 = 2523.0 / 32.0;
const PQ_C1: f64 = 3424.0 / 4096.0;
const PQ_C2: f64 = 2413.0 / 128.0;
const PQ_C3: f64 = 2392.0 / 128.0;
const HLG_A: f64 = 0.178_832_77;
const HLG_B: f64 = 0.284_668_92;
const HLG_C: f64 = 0.559_910_73;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalMatrix {
    Bt709,
    Bt2020Ncl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalRange {
    Full,
    Limited,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChromaSiting {
    NotApplicable,
    CoSitedWithLuma,
    CenteredBetweenLumaSamples,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HdrInput {
    Hlg,
    Pq,
}

pub const VECTOR_CHROMA_SITING: ChromaSiting = ChromaSiting::NotApplicable;

pub fn encoded_luma(rgb_code: Rgb, matrix: SignalMatrix) -> f64 {
    let weights = match matrix {
        SignalMatrix::Bt709 => BT709_LUMA,
        SignalMatrix::Bt2020Ncl => BT2020_NCL_LUMA,
    };
    dot(weights, rgb_code)
}

pub fn encoded_ycbcr(rgb_code: Rgb, matrix: SignalMatrix) -> [f64; 3] {
    let weights = match matrix {
        SignalMatrix::Bt709 => BT709_LUMA,
        SignalMatrix::Bt2020Ncl => BT2020_NCL_LUMA,
    };
    let [kr, _, kb] = weights;
    let y = dot(weights, rgb_code);
    [
        y,
        (rgb_code[2] - y) / (2.0 * (1.0 - kb)),
        (rgb_code[0] - y) / (2.0 * (1.0 - kr)),
    ]
}

pub fn linear_luminance(linear_rgb: Rgb, primaries: SignalMatrix) -> f64 {
    let weights = match primaries {
        SignalMatrix::Bt709 => BT709_LUMA,
        SignalMatrix::Bt2020Ncl => BT2020_NCL_LUMA,
    };
    dot(weights, linear_rgb)
}

pub fn quantize_signal(value: f64, bit_depth: u8, range: SignalRange) -> Option<u16> {
    let scale = bit_scale(bit_depth)?;
    let max_code = (1_u32 << bit_depth) - 1;
    let value = finite_unit(value);
    let code = match range {
        SignalRange::Full => value * f64::from(max_code),
        SignalRange::Limited => f64::from(16 * scale) + value * f64::from(219 * scale),
    };
    Some(code.round().clamp(0.0, f64::from(max_code)) as u16)
}

pub fn quantize_chroma(value: f64, bit_depth: u8, range: SignalRange) -> Option<u16> {
    let scale = bit_scale(bit_depth)?;
    let max_code = (1_u32 << bit_depth) - 1;
    let value = if value.is_nan() { 0.0 } else { value };
    let code = match range {
        SignalRange::Full => 0.5 * f64::from(max_code) + value * f64::from(max_code),
        SignalRange::Limited => f64::from(128 * scale) + value * f64::from(224 * scale),
    };
    Some(code.round().clamp(0.0, f64::from(max_code)) as u16)
}

pub fn decode_signal(code: u16, bit_depth: u8, range: SignalRange) -> Option<f64> {
    let scale = bit_scale(bit_depth)?;
    let max_code = (1_u32 << bit_depth) - 1;
    if u32::from(code) > max_code {
        return None;
    }
    let decoded = match range {
        SignalRange::Full => f64::from(code) / f64::from(max_code),
        SignalRange::Limited => (f64::from(code) - f64::from(16 * scale)) / f64::from(219 * scale),
    };
    Some(decoded.clamp(0.0, 1.0))
}

pub fn decode_chroma(code: u16, bit_depth: u8, range: SignalRange) -> Option<f64> {
    let scale = bit_scale(bit_depth)?;
    let max_code = (1_u32 << bit_depth) - 1;
    if u32::from(code) > max_code {
        return None;
    }
    let decoded = match range {
        SignalRange::Full => f64::from(code) / f64::from(max_code) - 0.5,
        SignalRange::Limited => (f64::from(code) - f64::from(128 * scale)) / f64::from(224 * scale),
    };
    Some(decoded)
}

pub fn apply_rows(matrix: &MatrixRows, rgb: Rgb) -> Rgb {
    std::array::from_fn(|row| dot(matrix[row], rgb))
}

pub fn linear_bt2020_to_bt709(rgb: Rgb) -> Rgb {
    apply_rows(&BT2020_TO_BT709_ROWS, rgb)
}

pub fn linear_bt709_to_bt2020(rgb: Rgb) -> Rgb {
    apply_rows(&BT709_TO_BT2020_ROWS, rgb)
}

pub fn pq_eotf(signal: f64) -> f64 {
    let signal = finite_unit(signal);
    let power = signal.powf(1.0 / PQ_M2);
    let ratio = (power - PQ_C1).max(0.0) / (PQ_C2 - PQ_C3 * power);
    HDR_TO_SDR_V1_PQ_PEAK_NITS * ratio.powf(1.0 / PQ_M1)
}

pub fn pq_oetf(nits: f64) -> f64 {
    let nits =
        finite_nonnegative(nits).min(HDR_TO_SDR_V1_PQ_PEAK_NITS) / HDR_TO_SDR_V1_PQ_PEAK_NITS;
    let power = nits.powf(PQ_M1);
    ((PQ_C1 + PQ_C2 * power) / (1.0 + PQ_C3 * power)).powf(PQ_M2)
}

pub fn hlg_oetf(scene_linear: f64) -> f64 {
    let light = finite_nonnegative(scene_linear);
    if light <= 1.0 / 12.0 {
        (3.0 * light).sqrt()
    } else {
        HLG_A * (12.0 * light - HLG_B).ln() + HLG_C
    }
}

pub fn hlg_eotf(signal: f64) -> f64 {
    let signal = finite_unit(signal);
    if signal <= 0.5 {
        signal * signal / 3.0
    } else {
        (((signal - HLG_C) / HLG_A).exp() + HLG_B) / 12.0
    }
}

pub fn hlg_ootf(scene_linear: Rgb, peak_nits: f64, system_gamma: f64) -> Rgb {
    if !valid_hlg_parameters(peak_nits, system_gamma) {
        return [0.0; 3];
    }
    let scene_linear = scene_linear.map(finite_nonnegative);
    let scene_luminance = linear_luminance(scene_linear, SignalMatrix::Bt2020Ncl);
    if scene_luminance == 0.0 {
        return [0.0; 3];
    }
    let display_scale = peak_nits * scene_luminance.powf(system_gamma - 1.0);
    scene_linear.map(|channel| channel * display_scale)
}

pub fn hlg_inverse_ootf(display_nits: Rgb, peak_nits: f64, system_gamma: f64) -> Rgb {
    if !valid_hlg_parameters(peak_nits, system_gamma) {
        return [0.0; 3];
    }
    let display_nits = display_nits.map(finite_nonnegative);
    let display_luminance = linear_luminance(display_nits, SignalMatrix::Bt2020Ncl);
    if display_luminance == 0.0 {
        return [0.0; 3];
    }
    let scene_luminance = (display_luminance / peak_nits).powf(1.0 / system_gamma);
    let display_scale = peak_nits * scene_luminance.powf(system_gamma - 1.0);
    if display_scale <= 0.0 {
        return [0.0; 3];
    }
    display_nits.map(|channel| channel / display_scale)
}

pub fn linear_blend(first: Rgb, second: Rgb, coverage: f64) -> Rgb {
    let coverage = finite_unit(coverage);
    std::array::from_fn(|channel| first[channel] * (1.0 - coverage) + second[channel] * coverage)
}

pub fn hdr_to_sdr_v1(encoding: HdrInput, signal: Rgb) -> Rgb {
    let signal = signal.map(finite_unit);
    let rec2020_nits = match encoding {
        HdrInput::Pq => signal.map(pq_eotf),
        HdrInput::Hlg => {
            let scene = signal.map(hlg_eotf);
            let luminance = linear_luminance(scene, SignalMatrix::Bt2020Ncl);
            let scale =
                HDR_TO_SDR_V1_HLG_PEAK_NITS * luminance.powf(HDR_TO_SDR_V1_HLG_SYSTEM_GAMMA - 1.0);
            scene.map(|channel| channel * scale)
        }
    };
    let rec709_relative =
        linear_bt2020_to_bt709(rec2020_nits.map(|nits| nits / HDR_TO_SDR_V1_REFERENCE_WHITE_NITS));
    rec709_relative.map(|linear| reference_rec709_oetf(reference_roll_off(linear.max(0.0))))
}

pub fn reference_rec709_oetf(linear: f64) -> f64 {
    if linear < 0.018 {
        linear * 4.5
    } else {
        1.099 * linear.powf(0.45) - 0.099
    }
}

pub fn reference_rec709_eotf(code: f64) -> f64 {
    if code < 0.081 {
        code / 4.5
    } else {
        ((code + 0.099) / 1.099).powf(1.0 / 0.45)
    }
}

fn reference_roll_off(linear: f64) -> f64 {
    if linear <= HDR_TO_SDR_V1_ROLL_OFF_START {
        linear
    } else {
        let range = 1.0 - HDR_TO_SDR_V1_ROLL_OFF_START;
        let excess = (linear - HDR_TO_SDR_V1_ROLL_OFF_START) / range;
        HDR_TO_SDR_V1_ROLL_OFF_START + range * excess / (1.0 + excess)
    }
}

fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

fn bit_scale(bit_depth: u8) -> Option<u32> {
    (8..=16)
        .contains(&bit_depth)
        .then(|| 1_u32 << (bit_depth - 8))
}

fn finite_unit(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn finite_nonnegative(value: f64) -> f64 {
    if !value.is_finite() {
        0.0
    } else {
        value.max(0.0)
    }
}

fn valid_hlg_parameters(peak_nits: f64, system_gamma: f64) -> bool {
    peak_nits.is_finite() && peak_nits > 0.0 && system_gamma.is_finite() && system_gamma > 0.0
}

#[cfg(test)]
#[path = "reference_tests.rs"]
mod tests;
