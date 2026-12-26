use super::axis::{Marker, markers};
use super::luminance::absolute_nits;
use super::measurement::measure;
use super::signal::{Depth, Signal};
use crate::color::reference::{pq_eotf, pq_oetf};

#[test]
fn sdr_scale_puts_legal_black_and_white_at_zero_and_hundred_ire() {
    let scale = markers(Signal::Sdr);
    let black = scale
        .iter()
        .find(|placed| placed.marker == Marker::LegalBlack)
        .expect("legal black");
    let white = scale
        .iter()
        .find(|placed| placed.marker == Marker::LegalWhite)
        .expect("legal white");
    assert!((black.code - 16.0 / 255.0).abs() < 1e-12);
    assert!((white.code - 235.0 / 255.0).abs() < 1e-12);
    let half = scale
        .iter()
        .find(|placed| placed.marker == Marker::Ire(50))
        .expect("50 IRE tick");
    assert!((half.code - (16.0 + 109.5) / 255.0).abs() < 1e-12);
}

#[test]
fn pq_nit_ticks_sit_on_the_absolute_luminance_axis() {
    let scale = markers(Signal::Pq);
    let at_203 = scale
        .iter()
        .find(|placed| placed.nits == Some(203.0))
        .expect("203 nit tick");
    assert!((at_203.code - pq_oetf(203.0)).abs() < 1e-12);
    assert!(
        scale
            .iter()
            .all(|placed| placed.nits_code() == Some(placed.code))
    );
}

#[test]
fn hlg_seventy_five_percent_is_about_203_display_nits() {
    let scale = markers(Signal::Hlg);
    let reference = scale
        .iter()
        .find(|placed| placed.marker == Marker::Percent(75))
        .expect("75 percent tick");
    let nits = reference.nits.expect("display-derived nits");
    assert!((nits - 203.0).abs() < 1.0, "{nits}");
}

#[test]
fn luminance_is_weighted_in_linear_light_not_in_code_values() {
    let gray = absolute_nits([0.5; 3], Signal::Pq).expect("PQ nits");
    assert!((gray - pq_eotf(0.5)).abs() < 1e-9);
    let red = absolute_nits([1.0, 0.0, 0.0], Signal::Pq).expect("PQ nits");
    assert!((red - 2_627.0).abs() < 1e-6, "{red}");
}

#[test]
fn luminance_plane_is_filled_only_for_hdr_signals() {
    let rgb = [[0.75_f32; 3], [0.5; 3]];
    let sdr = measure(2, 1, Signal::Sdr, Depth::Eight, &rgb).expect("two pixels");
    assert!(sdr.raster.luminance.iter().all(|&count| count == 0));
    let pq = measure(2, 1, Signal::Pq, Depth::Ten, &rgb).expect("two pixels");
    let total: u32 = pq.raster.luminance.iter().sum();
    assert_eq!(total, pq.samples);
}
