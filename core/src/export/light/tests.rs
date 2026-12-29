use super::meter::Meter;
use super::{ContentLight, Luminance, for_transfer, luminance_of, metadata_issue};
use crate::compositor::Frame;
use crate::export::colour::{AndroidFormat, Reason};
use crate::export::mp4::SampleDescription;
use crate::model::ColourTransfer;
use serde_json::json;

const TOLERANCE: f64 = 1e-9;

fn frame(pixels: &[[f32; 4]]) -> Frame {
    Frame::new(pixels.len(), 1, pixels.to_vec()).expect("one-row frame")
}

fn pq_meter(frames: &[&[[f32; 4]]]) -> Option<Luminance> {
    let mut meter = Meter::for_transfer(ColourTransfer::Pq);
    for pixels in frames {
        meter.observe(&frame(pixels));
    }
    meter.finish()
}

#[test]
fn meter_takes_peak_pixel_and_frame_average_in_nits_and_max_fall_over_frames() {
    let bright_half: [[f32; 4]; 2] = [[1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 0.0, 1.0]];
    let black: [[f32; 4]; 2] = [[0.0; 4]; 2];
    let light = pq_meter(&[&bright_half[..], &black[..]]).expect("measured");
    assert!((light.max_cll - 10_000.0).abs() < TOLERANCE);
    assert!((light.max_fall - 5_000.0).abs() < TOLERANCE);
}

#[test]
fn meter_uses_the_largest_channel_and_clamps_above_nominal_peak() {
    let pixel: [[f32; 4]; 1] = [[0.0, 2.0, 0.5, 1.0]];
    let light = pq_meter(&[&pixel[..]]).expect("measured");
    assert!((light.max_cll - 10_000.0).abs() < TOLERANCE);
    assert!((light.max_fall - 10_000.0).abs() < TOLERANCE);
}

#[test]
fn meter_is_unavailable_without_frames_for_hlg_or_when_pixels_were_not_observed() {
    assert_eq!(Meter::for_transfer(ColourTransfer::Pq).finish(), None);
    let mut hlg = Meter::for_transfer(ColourTransfer::Hlg);
    hlg.observe(&frame(&[[1.0, 1.0, 1.0, 1.0]]));
    assert_eq!(hlg.finish(), None);
    let mut partial = Meter::for_transfer(ColourTransfer::Pq);
    partial.observe(&frame(&[[1.0, 1.0, 1.0, 1.0]]));
    partial.unmeasured();
    assert_eq!(partial.finish(), None);
}

#[test]
fn chunk_maxima_combine_and_round_to_whole_nits() {
    let parts = [
        Some(Luminance {
            max_cll: 1000.4,
            max_fall: 400.0,
        }),
        Some(Luminance {
            max_cll: 800.0,
            max_fall: 450.2,
        }),
    ];
    assert_eq!(
        for_transfer(Some(ColourTransfer::Pq), parts),
        Some(ContentLight {
            max_cll: 1000,
            max_fall: 450
        })
    );
    let rounded = [Some(Luminance {
        max_cll: 1000.6,
        max_fall: 1.0,
    })];
    assert_eq!(
        for_transfer(Some(ColourTransfer::Pq), rounded),
        Some(ContentLight {
            max_cll: 1001,
            max_fall: 1
        })
    );
}

#[test]
fn one_unmeasured_chunk_or_a_non_pq_target_omits_the_light_level() {
    let known = Some(Luminance {
        max_cll: 900.0,
        max_fall: 300.0,
    });
    assert_eq!(for_transfer(Some(ColourTransfer::Pq), [known, None]), None);
    assert_eq!(
        for_transfer(
            Some(ColourTransfer::Pq),
            std::iter::empty::<Option<Luminance>>()
        ),
        None
    );
    assert_eq!(for_transfer(Some(ColourTransfer::Hlg), [known]), None);
    assert_eq!(for_transfer(None, [known]), None);
}

#[test]
fn chunk_evidence_reads_measured_luminance_and_treats_null_as_unmeasured() {
    let measured = json!({"encoder": {"luminance": {"maxCll": 1000.0, "maxFall": 400.5}}});
    assert_eq!(
        luminance_of(&measured),
        Some(Luminance {
            max_cll: 1000.0,
            max_fall: 400.5
        })
    );
    assert_eq!(luminance_of(&json!({"encoder": {"luminance": null}})), None);
    assert_eq!(luminance_of(&json!({"encoder": {}})), None);
}

#[test]
fn clli_payload_is_two_big_endian_words_and_rejects_other_lengths() {
    assert_eq!(
        ContentLight::from_clli(&[0x03, 0xE8, 0x01, 0x90]),
        Some(ContentLight {
            max_cll: 1000,
            max_fall: 400
        })
    );
    assert_eq!(ContentLight::from_clli(&[0x03, 0xE8, 0x01]), None);
}

fn track(light: Option<ContentLight>, hdr_metadata: bool) -> SampleDescription {
    SampleDescription {
        mime: "video/hevc".to_owned(),
        container_colour: Vec::new(),
        icc: false,
        headers: Vec::new(),
        hdr_metadata,
        display_rotation: Some(0),
        content_light: light,
    }
}

fn android(hdr_static: bool) -> AndroidFormat {
    AndroidFormat {
        mime: None,
        standard: None,
        transfer: None,
        range: None,
        profile: None,
        width: None,
        height: None,
        pixel_format: None,
        hdr_static,
    }
}

const WRITTEN: ContentLight = ContentLight {
    max_cll: 1000,
    max_fall: 400,
};
const OTHER: ContentLight = ContentLight {
    max_cll: 1000,
    max_fall: 401,
};

#[test]
fn a_written_light_level_is_accepted_only_when_it_matches_the_measurement() {
    let explained = android(true);
    assert_eq!(
        metadata_issue(
            &track(Some(WRITTEN), false),
            Some(&explained),
            Some(WRITTEN)
        ),
        None
    );
    let mismatch = metadata_issue(&track(Some(OTHER), false), None, Some(WRITTEN));
    assert_eq!(
        mismatch.map(|finding| finding.reason),
        Some(Reason::Mismatch)
    );
    let missing = metadata_issue(&track(None, false), None, Some(WRITTEN));
    assert_eq!(missing.map(|finding| finding.reason), Some(Reason::Missing));
}

#[test]
fn unexplained_metadata_still_holds() {
    let unexpected = metadata_issue(&track(Some(WRITTEN), false), None, None);
    assert_eq!(
        unexpected.map(|finding| finding.reason),
        Some(Reason::Unsupported)
    );
    let platform_only = metadata_issue(&track(None, false), Some(&android(true)), None);
    assert_eq!(
        platform_only.map(|finding| finding.reason),
        Some(Reason::Unsupported)
    );
    let mastering = metadata_issue(&track(Some(WRITTEN), true), None, Some(WRITTEN));
    assert_eq!(
        mastering.map(|finding| finding.reason),
        Some(Reason::Unsupported)
    );
    assert_eq!(
        metadata_issue(&track(None, false), Some(&android(false)), None),
        None
    );
}
