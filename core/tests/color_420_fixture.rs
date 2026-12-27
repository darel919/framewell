type Rgb = [f64; 3];

const WIDTH: usize = 4;
const HEIGHT: usize = 4;
const PATTERN: [[Rgb; WIDTH]; HEIGHT] = [
    [
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
    ],
    [
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
    ],
    [
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.5, 0.5, 0.5],
        [0.5, 0.5, 0.5],
    ],
    [
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.5, 0.5, 0.5],
        [0.5, 0.5, 0.5],
    ],
];

const EXPECTED_LUMA: [u16; WIDTH * HEIGHT] = [
    294, 116, 116, 116, 294, 116, 116, 116, 658, 658, 502, 502, 658, 658, 502, 502,
];
const EXPECTED_CENTERED_CHROMA: [u16; 8] = [673, 718, 960, 476, 189, 100, 512, 512];
const EXPECTED_P010: [u8; 48] = [
    128, 73, 0, 29, 0, 29, 0, 29, 128, 73, 0, 29, 0, 29, 0, 29, 128, 164, 128, 164, 128, 125, 128,
    125, 128, 164, 128, 164, 128, 125, 128, 125, 64, 168, 128, 179, 0, 240, 0, 119, 64, 47, 0, 25,
    0, 128, 0, 128,
];

#[derive(Clone, Copy)]
enum Siting {
    Centered,
    TopLeft,
}

#[derive(Clone, Copy)]
struct Encoding {
    kr: f64,
    kb: f64,
    siting: Siting,
    full_range: bool,
    eight_bit_bottleneck: bool,
}

const BT2020_LIMITED_10BIT: Encoding = Encoding {
    kr: 0.2627,
    kb: 0.0593,
    siting: Siting::Centered,
    full_range: false,
    eight_bit_bottleneck: false,
};

fn encoded_ycbcr(rgb: Rgb, encoding: Encoding) -> Rgb {
    let kg = 1.0 - encoding.kr - encoding.kb;
    let luma = encoding.kr * rgb[0] + kg * rgb[1] + encoding.kb * rgb[2];
    let cb = (rgb[2] - luma) / (2.0 * (1.0 - encoding.kb));
    let cr = (rgb[0] - luma) / (2.0 * (1.0 - encoding.kr));
    [luma, cb, cr]
}

fn quantize_luma(value: f64, encoding: Encoding) -> u16 {
    let code = if encoding.full_range {
        value * 1023.0
    } else {
        64.0 + value * 876.0
    };
    bottleneck(code.round() as u16, encoding)
}

fn quantize_chroma(value: f64, encoding: Encoding) -> u16 {
    let code = if encoding.full_range {
        512.0 + value * 1023.0
    } else {
        512.0 + value * 896.0
    };
    bottleneck(code.round() as u16, encoding)
}

fn bottleneck(code: u16, encoding: Encoding) -> u16 {
    if encoding.eight_bit_bottleneck {
        (code >> 2) << 2
    } else {
        code
    }
}

fn luma_codes(encoding: Encoding) -> Vec<u16> {
    PATTERN
        .into_iter()
        .flatten()
        .map(|rgb| quantize_luma(encoded_ycbcr(rgb, encoding)[0], encoding))
        .collect()
}

fn chroma_codes(encoding: Encoding) -> Vec<u16> {
    let mut output = Vec::with_capacity(8);
    for block_y in 0..HEIGHT / 2 {
        for block_x in 0..WIDTH / 2 {
            let (cb, cr) = match encoding.siting {
                Siting::Centered => centered_chroma(encoding, block_x, block_y),
                Siting::TopLeft => {
                    let [_, cb, cr] = encoded_ycbcr(PATTERN[block_y * 2][block_x * 2], encoding);
                    (cb, cr)
                }
            };
            output.push(quantize_chroma(cb, encoding));
            output.push(quantize_chroma(cr, encoding));
        }
    }
    output
}

fn centered_chroma(encoding: Encoding, block_x: usize, block_y: usize) -> (f64, f64) {
    let mut cb = 0.0;
    let mut cr = 0.0;
    for row in 0..2 {
        for column in 0..2 {
            let [_, sample_cb, sample_cr] =
                encoded_ycbcr(PATTERN[block_y * 2 + row][block_x * 2 + column], encoding);
            cb += sample_cb / 4.0;
            cr += sample_cr / 4.0;
        }
    }
    (cb, cr)
}

fn p010_bytes(encoding: Encoding) -> [u8; 48] {
    let mut bytes = [0; 48];
    let words = luma_codes(encoding)
        .into_iter()
        .chain(chroma_codes(encoding));
    for (index, code) in words.enumerate() {
        let word = (code << 6).to_le_bytes();
        bytes[index * 2..index * 2 + 2].copy_from_slice(&word);
    }
    bytes
}

#[test]
fn patterned_bt2020_limited_10bit_420_fixture_freezes_edge_siting_and_p010_layout() {
    assert_eq!(luma_codes(BT2020_LIMITED_10BIT), EXPECTED_LUMA);
    assert_eq!(chroma_codes(BT2020_LIMITED_10BIT), EXPECTED_CENTERED_CHROMA);
    assert_eq!(p010_bytes(BT2020_LIMITED_10BIT), EXPECTED_P010);
    assert_eq!(
        EXPECTED_CENTERED_CHROMA[0..2],
        [673, 718],
        "the top-left block averages its red and blue samples"
    );
    assert!(
        EXPECTED_P010
            .as_chunks::<2>()
            .0
            .iter()
            .all(|word| u16::from_le_bytes(*word) & 0x3f == 0),
        "10-bit samples occupy the most significant bits of each P010 word"
    );
}

#[test]
fn induced_matrix_siting_range_and_depth_faults_change_the_frozen_fixture() {
    let flips = [
        (
            "601-style luma weights in place of BT.2020",
            Encoding {
                kr: 0.2126,
                kb: 0.0722,
                ..BT2020_LIMITED_10BIT
            },
        ),
        (
            "top-left chroma siting in place of centred siting",
            Encoding {
                siting: Siting::TopLeft,
                ..BT2020_LIMITED_10BIT
            },
        ),
        (
            "full-range codes in place of limited range",
            Encoding {
                full_range: true,
                ..BT2020_LIMITED_10BIT
            },
        ),
        (
            "an 8-bit bottleneck before 10-bit packing",
            Encoding {
                eight_bit_bottleneck: true,
                ..BT2020_LIMITED_10BIT
            },
        ),
    ];
    for (fault, encoding) in flips {
        assert_ne!(
            p010_bytes(encoding),
            EXPECTED_P010,
            "the fixture must detect: {fault}"
        );
    }
}

const PQ_M1: f64 = 2610.0 / 16384.0;
const PQ_M2: f64 = 2523.0 / 32.0;
const PQ_C1: f64 = 3424.0 / 4096.0;
const PQ_C2: f64 = 2413.0 / 128.0;
const PQ_C3: f64 = 2392.0 / 128.0;
const HLG_A: f64 = 0.17883277;
const HLG_B: f64 = 0.28466892;
const HLG_C: f64 = 0.55991073;

fn pq_nits(signal: f64) -> f64 {
    let power = signal.powf(1.0 / PQ_M2);
    let ratio = (power - PQ_C1).max(0.0) / (PQ_C2 - PQ_C3 * power);
    10_000.0 * ratio.powf(1.0 / PQ_M1)
}

fn hlg_neutral_nits(signal: f64) -> f64 {
    let scene = if signal <= 0.5 {
        signal * signal / 3.0
    } else {
        (((signal - HLG_C) / HLG_A).exp() + HLG_B) / 12.0
    };
    1000.0 * scene.powf(1.2)
}

#[test]
fn a_neutral_patch_decodes_to_its_pq_level_and_flips_under_hlg() {
    let neutral_code = 509.0_f64;
    let signal = (neutral_code - 64.0) / 876.0;
    let pq = pq_nits(signal);
    let hlg = hlg_neutral_nits(signal);
    assert!((pq - 100.0).abs() < 1.0, "PQ decodes to {pq} nits");
    assert!(
        (pq - hlg).abs() > 20.0,
        "HLG decodes the same code to {hlg} nits, which must be detected as a transfer fault"
    );
}

#[test]
fn hlg_reference_display_maps_a_75_percent_signal_to_about_203_nits() {
    assert!((hlg_neutral_nits(0.75) - 203.0).abs() < 1.0);
}
