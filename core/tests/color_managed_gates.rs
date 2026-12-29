use framewell_core::compositor::Frame;
use framewell_core::model::{
    Clip, ColourIntent, ColourStandard, ColourTags, ColourTransfer, Media, MediaKind, Project,
    Sequence, SequenceColourPolicy, Track, TrackKind, Us,
};
use framewell_core::render::Lut3d;
use framewell_core::render::fault::{Intent, Session};
use framewell_core::render::golden::managed::{Domain, measure, preview_matches_delivery};
use framewell_core::render::software::{FrameSource, render_delivery_observed, render_preview_at};

fn sdr_patches() -> Frame {
    Frame::from_fn(4, 4, |x, y| {
        [0.1 + 0.25 * x as f32, 0.2 + 0.2 * y as f32, 0.5, 1.0]
    })
}

fn one_code_off(frame: &Frame) -> Frame {
    let step = 1.0 / 255.0;
    Frame::from_fn(frame.width(), frame.height(), |x, y| {
        let [red, green, blue, alpha] = frame.pixel(x, y);
        [red + step, green + step, blue + step, alpha]
    })
}

fn decoded_as_bt601(frame: &Frame) -> Frame {
    Frame::from_fn(frame.width(), frame.height(), |x, y| {
        let [red, green, blue, alpha] = frame.pixel(x, y);
        let luma = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
        let cb = (blue - luma) / 1.8556;
        let cr = (red - luma) / 1.5748;
        [
            luma + 1.402 * cr,
            luma - 0.344136 * cb - 0.714136 * cr,
            luma + 1.772 * cb,
            alpha,
        ]
    })
}

fn pq_patches() -> Frame {
    Frame::from_fn(4, 4, |x, y| {
        let code = 0.5 + 0.1 * x as f32 + 0.05 * y as f32;
        [code, code, code, 1.0]
    })
}

fn shifted_codes(frame: &Frame, shift: f32) -> Frame {
    Frame::from_fn(frame.width(), frame.height(), |x, y| {
        let [red, green, blue, alpha] = frame.pixel(x, y);
        [red + shift, green + shift, blue + shift, alpha]
    })
}

#[test]
fn identical_sdr_patches_pass_the_managed_gate_with_zero_difference() {
    let patches = sdr_patches();
    let summary = measure(Domain::Sdr, &patches, &patches).expect("same geometry");
    assert_eq!(summary.max, 0.0);
    assert!(preview_matches_delivery(Domain::Sdr, &patches, &patches).is_ok());
}

#[test]
fn one_code_of_eight_bit_error_passes_the_sdr_gate() {
    let patches = sdr_patches();
    let summary = preview_matches_delivery(Domain::Sdr, &patches, &one_code_off(&patches));
    assert!(summary.is_ok(), "{summary:?}");
}

#[test]
fn a_bt601_decode_of_bt709_patches_fails_the_sdr_gate() {
    let patches = sdr_patches();
    let delivered = decoded_as_bt601(&patches);
    assert!(preview_matches_delivery(Domain::Sdr, &patches, &delivered).is_err());
}

#[test]
fn an_identical_pq_patch_passes_the_hdr_gate() {
    let patches = pq_patches();
    assert!(preview_matches_delivery(Domain::Hdr, &patches, &patches).is_ok());
}

#[test]
fn one_ten_bit_code_passes_the_hdr_gate_but_a_large_shift_fails() {
    let patches = pq_patches();
    let one_code = shifted_codes(&patches, 1.0 / 1023.0);
    assert!(preview_matches_delivery(Domain::Hdr, &patches, &one_code).is_ok());
    let shifted = shifted_codes(&patches, 0.05);
    assert!(preview_matches_delivery(Domain::Hdr, &patches, &shifted).is_err());
}

#[test]
fn a_non_finite_sample_fails_the_gate_instead_of_being_hidden() {
    let patches = sdr_patches();
    let broken = Frame::from_fn(4, 4, |x, y| {
        if (x, y) == (0, 0) {
            [f32::NAN, 0.5, 0.5, 1.0]
        } else {
            patches.pixel(x, y)
        }
    });
    assert!(preview_matches_delivery(Domain::Sdr, &patches, &broken).is_err());
}

#[test]
fn mismatched_geometry_and_translucent_frames_are_rejected() {
    let patches = sdr_patches();
    let smaller = Frame::from_fn(2, 2, |_, _| [0.5, 0.5, 0.5, 1.0]);
    assert!(measure(Domain::Sdr, &patches, &smaller).is_err());
    let translucent = Frame::from_fn(4, 4, |x, y| {
        let [red, green, blue, _] = patches.pixel(x, y);
        [red, green, blue, 0.5]
    });
    assert!(measure(Domain::Sdr, &patches, &translucent).is_err());
}

struct Patch;

impl FrameSource for Patch {
    fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        Ok(Frame::from_fn(4, 4, |x, y| {
            [0.2 + 0.1 * x as f32, 0.3 + 0.1 * y as f32, 0.5, 1.0]
        }))
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT source for {path}"))
    }
}

fn managed_sdr_project() -> Project {
    let media = Media {
        id: "sdr".into(),
        uri: "content://sdr".into(),
        duration_us: 2_000_000,
        kind: MediaKind::Video,
        colour: Some(ColourTags {
            standard: ColourStandard::Bt709,
            transfer: ColourTransfer::Sdr,
        }),
        ..Media::default()
    };
    let clip = Clip {
        id: "clip".into(),
        media_id: Some("sdr".into()),
        start_us: 0,
        duration_us: 1_000_000,
        ..Clip::default()
    };
    let sequence = Sequence {
        id: "main".into(),
        colour_policy: SequenceColourPolicy {
            intent: ColourIntent::Rec709,
            ..SequenceColourPolicy::default()
        },
        tracks: vec![Track {
            id: "video-1".into(),
            kind: TrackKind::Video,
            clips: vec![clip],
            ..Track::default()
        }],
        ..Sequence::default()
    };
    Project {
        media: vec![media],
        sequences: vec![sequence],
        active_sequence_id: "main".into(),
        ..Project::default()
    }
}

#[test]
fn an_sdr_preview_passes_the_managed_gate_against_its_delivery_on_the_same_frame() {
    let project = managed_sdr_project();
    let preview = render_preview_at(&project, 500_000, (4, 4), &Patch).expect("preview renders");
    let mut session = Session::new(Intent::Export);
    let delivery = render_delivery_observed(
        &project,
        500_000,
        (4, 4),
        &Patch,
        &mut session,
        ColourTransfer::Sdr,
    )
    .expect("delivery renders");
    preview_matches_delivery(Domain::Sdr, &preview, &delivery)
        .expect("the SDR preview matches its delivery");
}
