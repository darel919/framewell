use framewell_core::color::difference::ciede2000::delta_e;
use framewell_core::color::difference::cielab::rec709_to_lab;
use framewell_core::color::difference::itp::{delta_e_itp, ictcp_from_nits};
use framewell_core::color::difference::summary::{Limits, summarise};
use framewell_core::color::reference::pq_oetf;

const SHARMA_TOLERANCE: f64 = 1e-4;
const LAB_TOLERANCE: f64 = 0.01;

type LabPair = ([f64; 3], [f64; 3], f64);

const SHARMA_PAIRS: [LabPair; 34] = [
    ([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485], 2.0425),
    ([50.0, 3.1571, -77.2803], [50.0, 0.0, -82.7485], 2.8615),
    ([50.0, 2.8361, -74.0200], [50.0, 0.0, -82.7485], 3.4412),
    ([50.0, -1.3802, -84.2814], [50.0, 0.0, -82.7485], 1.0000),
    ([50.0, -1.1848, -84.8006], [50.0, 0.0, -82.7485], 1.0000),
    ([50.0, -0.9009, -85.5211], [50.0, 0.0, -82.7485], 1.0000),
    ([50.0, 0.0, 0.0], [50.0, -1.0, 2.0], 2.3669),
    ([50.0, -1.0, 2.0], [50.0, 0.0, 0.0], 2.3669),
    ([50.0, 2.49, -0.0010], [50.0, -2.49, 0.0009], 7.1792),
    ([50.0, 2.49, -0.0010], [50.0, -2.49, 0.0010], 7.1792),
    ([50.0, 2.49, -0.0010], [50.0, -2.49, 0.0011], 7.2195),
    ([50.0, 2.49, -0.0010], [50.0, -2.49, 0.0012], 7.2195),
    ([50.0, -0.0010, 2.49], [50.0, 0.0009, -2.49], 4.8045),
    ([50.0, -0.0010, 2.49], [50.0, 0.0010, -2.49], 4.8045),
    ([50.0, -0.0010, 2.49], [50.0, 0.0011, -2.49], 4.7461),
    ([50.0, 2.5, 0.0], [50.0, 0.0, -2.5], 4.3065),
    ([50.0, 2.5, 0.0], [73.0, 25.0, -18.0], 27.1492),
    ([50.0, 2.5, 0.0], [61.0, -5.0, 29.0], 22.8977),
    ([50.0, 2.5, 0.0], [56.0, -27.0, -3.0], 31.9030),
    ([50.0, 2.5, 0.0], [58.0, 24.0, 15.0], 19.4535),
    ([50.0, 2.5, 0.0], [50.0, 3.1736, 0.5854], 1.0000),
    ([50.0, 2.5, 0.0], [50.0, 3.2972, 0.0], 1.0000),
    ([50.0, 2.5, 0.0], [50.0, 1.8634, 0.5757], 1.0000),
    ([50.0, 2.5, 0.0], [50.0, 3.2592, 0.3350], 1.0000),
    (
        [60.2574, -34.0099, 36.2677],
        [60.4626, -34.1751, 39.4387],
        1.2644,
    ),
    (
        [63.0109, -31.0961, -5.8663],
        [62.8187, -29.7946, -4.0864],
        1.2630,
    ),
    (
        [61.2901, 3.7196, -5.3901],
        [61.4292, 2.2480, -4.9620],
        1.8731,
    ),
    (
        [35.0831, -44.1164, 3.7933],
        [35.0232, -40.0716, 1.5901],
        1.8645,
    ),
    (
        [22.7233, 20.0904, -46.6940],
        [23.0331, 14.9730, -42.5619],
        2.0373,
    ),
    (
        [36.4612, 47.8580, 18.3852],
        [36.2715, 50.5065, 21.2231],
        1.4146,
    ),
    (
        [90.8027, -2.0831, 1.4410],
        [91.1528, -1.6435, 0.0447],
        1.4441,
    ),
    (
        [90.9257, -0.5406, -0.9208],
        [88.6381, -0.8985, -0.7239],
        1.5381,
    ),
    (
        [6.7747, -0.2908, -2.4247],
        [5.8714, -0.0985, -2.2286],
        0.6377,
    ),
    (
        [2.0776, 0.0795, -1.1350],
        [0.9033, -0.0636, -0.5514],
        0.9082,
    ),
];

#[test]
fn ciede2000_reproduces_every_published_sharma_pair() {
    let failures: Vec<String> = SHARMA_PAIRS
        .iter()
        .enumerate()
        .filter_map(|(index, (reference, sample, published))| {
            let got = delta_e(*reference, *sample);
            ((got - *published).abs() > SHARMA_TOLERANCE)
                .then(|| format!("pair {}: {got:.6}, published {published:.4}", index + 1))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn ciede2000_is_zero_for_identical_patches() {
    assert_eq!(delta_e([50.0, 2.5, 0.0], [50.0, 2.5, 0.0]), 0.0);
}

#[test]
fn cielab_tracks_published_srgb_primary_values() {
    let primaries = [
        ([1.0, 0.0, 0.0], [53.2408, 80.0925, 67.2032]),
        ([0.0, 1.0, 0.0], [87.7347, -86.1827, 83.1793]),
        ([0.0, 0.0, 1.0], [32.2970, 79.1875, -107.8602]),
    ];
    for (linear, published) in primaries {
        let lab = rec709_to_lab(linear);
        for (got, want) in lab.into_iter().zip(published) {
            assert!(
                (got - want).abs() < LAB_TOLERANCE,
                "{linear:?} gave {lab:?}, published {published:?}"
            );
        }
    }
}

#[test]
fn cielab_maps_display_white_to_the_origin_of_the_chroma_plane() {
    let [lightness, a, b] = rec709_to_lab([1.0; 3]);
    assert!((lightness - 100.0).abs() < 1e-9);
    assert!(a.abs() < 1e-9 && b.abs() < 1e-9);
}

#[test]
fn pq_neutrals_match_the_product_vectors() {
    for (nits, code) in [
        (100.0, 0.508078),
        (203.0, 0.580689),
        (1000.0, 0.751827),
        (4000.0, 0.902572),
    ] {
        assert!(
            (pq_oetf(nits) - code).abs() < 1e-6,
            "{nits} nits gave {}, expected {code}",
            pq_oetf(nits)
        );
    }
}

#[test]
fn ictcp_of_a_neutral_is_its_pq_intensity_with_no_chroma() {
    let [intensity, ct, cp] = ictcp_from_nits([100.0; 3]);
    assert!((intensity - 0.508078).abs() < 1e-6);
    assert!(ct.abs() < 1e-12 && cp.abs() < 1e-12);
}

#[test]
fn delta_e_itp_scales_a_neutral_intensity_step_by_720() {
    let delta = delta_e_itp(ictcp_from_nits([100.0; 3]), ictcp_from_nits([203.0; 3]));
    assert!((delta - 720.0 * (0.580689 - 0.508078)).abs() < 0.01);
    assert_eq!(
        delta_e_itp(ictcp_from_nits([50.0; 3]), ictcp_from_nits([50.0; 3])),
        0.0
    );
}

#[test]
fn summary_reports_mean_p95_maximum_and_worst_coordinate() {
    let samples: [((usize, usize), f64); 3] = [((0, 0), 1.0), ((1, 0), 3.0), ((0, 1), 2.0)];
    let summary = summarise(&samples).expect("three samples");
    assert_eq!(summary.count, 3);
    assert!((summary.mean - 2.0).abs() < 1e-12);
    assert_eq!(summary.max, 3.0);
    assert_eq!(summary.p95, 3.0);
    assert_eq!(summary.worst, (1, 0));
}

#[test]
fn summary_is_absent_for_no_samples_and_nan_fails_the_limits() {
    assert!(summarise(&[]).is_none());
    let summary = summarise(&[((0, 0), f64::NAN)]).expect("one sample");
    assert!(
        !Limits {
            mean: 1.0,
            max: 3.0
        }
        .accepts(&summary)
    );
}
