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

#[derive(Clone, Copy)]
struct Encoding {
    kr: f64,
    kb: f64,
    full_range: bool,
}

const BT709_LIMITED: Encoding = Encoding {
    kr: 0.2126,
    kb: 0.0722,
    full_range: false,
};
const BT709_FULL: Encoding = Encoding {
    kr: 0.2126,
    kb: 0.0722,
    full_range: true,
};
const BT601_LIMITED: Encoding = Encoding {
    kr: 0.299,
    kb: 0.114,
    full_range: false,
};

const EXPECTED_BT709_LIMITED_LUMA: [u8; 16] = [
    63, 32, 32, 32, 63, 32, 32, 32, 173, 173, 126, 126, 173, 173, 126, 126,
];
const EXPECTED_BT709_LIMITED_CHROMA: [u8; 8] = [171, 179, 240, 118, 42, 26, 128, 128];
const EXPECTED_BT709_FULL_LUMA: [u8; 16] = [
    54, 18, 18, 18, 54, 18, 18, 18, 182, 182, 128, 128, 182, 182, 128, 128,
];
const EXPECTED_BT709_FULL_CHROMA: [u8; 8] = [177, 186, 255, 116, 30, 12, 128, 128];
const EXPECTED_BT601_LIMITED_LUMA: [u8; 16] = [
    81, 41, 41, 41, 81, 41, 41, 41, 145, 145, 126, 126, 145, 145, 126, 126,
];
const EXPECTED_BT601_LIMITED_CHROMA: [u8; 8] = [165, 175, 240, 110, 54, 34, 128, 128];

fn encoded_ycbcr(rgb: Rgb, encoding: Encoding) -> Rgb {
    let kg = 1.0 - encoding.kr - encoding.kb;
    let luma = encoding.kr * rgb[0] + kg * rgb[1] + encoding.kb * rgb[2];
    let cb = (rgb[2] - luma) / (2.0 * (1.0 - encoding.kb));
    let cr = (rgb[0] - luma) / (2.0 * (1.0 - encoding.kr));
    [luma, cb, cr]
}

fn quantize(code: f64) -> u8 {
    code.round().clamp(0.0, 255.0) as u8
}

fn quantize_luma(value: f64, encoding: Encoding) -> u8 {
    quantize(if encoding.full_range {
        value * 255.0
    } else {
        16.0 + value * 219.0
    })
}

fn quantize_chroma(value: f64, encoding: Encoding) -> u8 {
    quantize(if encoding.full_range {
        128.0 + value * 255.0
    } else {
        128.0 + value * 224.0
    })
}

fn luma_codes(encoding: Encoding) -> Vec<u8> {
    PATTERN
        .into_iter()
        .flatten()
        .map(|rgb| quantize_luma(encoded_ycbcr(rgb, encoding)[0], encoding))
        .collect()
}

fn chroma_codes(encoding: Encoding) -> Vec<u8> {
    let mut output = Vec::with_capacity(8);
    for block_y in 0..HEIGHT / 2 {
        for block_x in 0..WIDTH / 2 {
            let (cb, cr) = centered_chroma(encoding, block_x, block_y);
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

fn legal(codes: &[u8], low: u8, high: u8) -> bool {
    codes.iter().all(|code| (low..=high).contains(code))
}

#[test]
fn bt709_limited_eight_bit_fixture_freezes_its_luma_and_chroma_codes() {
    assert_eq!(luma_codes(BT709_LIMITED), EXPECTED_BT709_LIMITED_LUMA);
    assert_eq!(chroma_codes(BT709_LIMITED), EXPECTED_BT709_LIMITED_CHROMA);
    assert!(legal(&luma_codes(BT709_LIMITED), 16, 235));
    assert!(legal(&chroma_codes(BT709_LIMITED), 16, 240));
}

#[test]
fn bt709_full_range_eight_bit_fixture_freezes_its_codes_and_the_primary_luma_vector() {
    assert_eq!(luma_codes(BT709_FULL), EXPECTED_BT709_FULL_LUMA);
    assert_eq!(chroma_codes(BT709_FULL), EXPECTED_BT709_FULL_CHROMA);
    let primaries = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let luma: Vec<u8> = primaries
        .into_iter()
        .map(|rgb| quantize_luma(encoded_ycbcr(rgb, BT709_FULL)[0], BT709_FULL))
        .collect();
    assert_eq!(luma, [54_u8, 182, 18]);
}

#[test]
fn bt601_limited_eight_bit_fixture_freezes_its_luma_and_chroma_codes() {
    assert_eq!(luma_codes(BT601_LIMITED), EXPECTED_BT601_LIMITED_LUMA);
    assert_eq!(chroma_codes(BT601_LIMITED), EXPECTED_BT601_LIMITED_CHROMA);
}

#[test]
fn induced_matrix_and_range_faults_change_the_fixture_they_perturb() {
    let faults = [
        (
            "BT.601 matrix in place of BT.709, limited",
            BT601_LIMITED,
            (&EXPECTED_BT709_LIMITED_LUMA, &EXPECTED_BT709_LIMITED_CHROMA),
        ),
        (
            "full range in place of limited, BT.709",
            Encoding {
                full_range: true,
                ..BT709_LIMITED
            },
            (&EXPECTED_BT709_LIMITED_LUMA, &EXPECTED_BT709_LIMITED_CHROMA),
        ),
        (
            "limited range in place of full, BT.709",
            Encoding {
                full_range: false,
                ..BT709_FULL
            },
            (&EXPECTED_BT709_FULL_LUMA, &EXPECTED_BT709_FULL_CHROMA),
        ),
        (
            "BT.601 matrix in place of BT.709, full range",
            Encoding {
                kr: BT601_LIMITED.kr,
                kb: BT601_LIMITED.kb,
                ..BT709_FULL
            },
            (&EXPECTED_BT709_FULL_LUMA, &EXPECTED_BT709_FULL_CHROMA),
        ),
    ];
    for (fault, encoding, (luma, chroma)) in faults {
        let detected = luma_codes(encoding) != *luma || chroma_codes(encoding) != *chroma;
        assert!(detected, "the fixture must detect: {fault}");
    }
}
