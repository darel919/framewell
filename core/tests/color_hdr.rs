use framewell_core::color::hdr::{Hdr, to_rec709};
use framewell_core::color::rec709::oetf;
use framewell_core::model::{ColourStandard, ColourTags, ColourTransfer};

fn grey(hdr: Hdr, signal: f32) -> [f32; 3] {
    to_rec709(hdr, [signal; 3])
}

#[test]
fn hlg_reference_white_lands_just_under_sdr_white() {
    let expected = oetf(0.9) as f32;
    for channel in grey(Hdr::Hlg, 0.75) {
        assert!((channel - expected).abs() < 5e-3, "{channel} vs {expected}");
    }
}

#[test]
fn pq_reference_white_matches_hlg_reference_white() {
    let hlg = grey(Hdr::Hlg, 0.75);
    let pq = grey(Hdr::Pq, 0.5807);
    for (a, b) in hlg.iter().zip(pq) {
        assert!((a - b).abs() < 8e-3, "{a} vs {b}");
    }
}

#[test]
fn highlights_roll_off_without_a_hard_clip_and_stay_neutral() {
    for hdr in [Hdr::Hlg, Hdr::Pq] {
        let mut previous = -1.0;
        for step in 0..=100 {
            let [red, green, blue] = grey(hdr, step as f32 / 100.0);
            assert!((red - green).abs() < 1e-3 && (green - blue).abs() < 1e-3);
            assert!(red >= previous, "{hdr:?} is not monotonic at {step}");
            previous = red;
        }
        assert!(grey(hdr, 0.0)[0].abs() < 1e-6);
    }
    assert!(grey(Hdr::Hlg, 1.0)[0] < 1.0);
    assert!(grey(Hdr::Hlg, 1.0)[0] > grey(Hdr::Hlg, 0.9)[0]);
}

#[test]
fn only_hlg_and_pq_tags_select_a_tone_map() {
    let tags = |transfer| {
        Some(ColourTags {
            standard: ColourStandard::Bt2020,
            transfer,
        })
    };
    assert_eq!(Hdr::of(tags(ColourTransfer::Hlg)), Some(Hdr::Hlg));
    assert_eq!(Hdr::of(tags(ColourTransfer::Pq)), Some(Hdr::Pq));
    assert_eq!(Hdr::of(tags(ColourTransfer::Sdr)), None);
    assert_eq!(Hdr::of(None), None);
}
