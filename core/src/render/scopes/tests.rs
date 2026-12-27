use super::axis::markers;
use super::bins::{BINS, DISPLAY};
use super::identity::Identity;
use super::layout::{LEN, flatten};
use super::measurement::{Sampling, measure, measure_iter_with_sampling};
use super::route::{
    Analysis, Reason, Route, Subject, Target, Timeline, decide, guard_degraded_preview,
};
use super::signal::{Depth, Signal};
use super::tap::Tap;
use super::targets::chroma_targets;
use crate::render::frame_evidence::frame_index;

const PQ_203_NITS_CODE: f64 = 0.580_689;

#[test]
fn pq_codes_stay_distinct_across_ten_bit_bins() {
    let rgb = [[594.0 / 1023.0; 3], [595.0 / 1023.0; 3]];
    let measured = measure(2, 1, Signal::Pq, Depth::Ten, &rgb).expect("two pixels");
    assert_eq!(measured.histogram.len(), BINS);
    assert_eq!(measured.histogram[594], 1);
    assert_eq!(measured.histogram[595], 1);
    let pq_reference = markers(Signal::Pq);
    let at_203 = pq_reference
        .iter()
        .find(|placed| placed.nits == Some(203.0))
        .expect("203 nit marker");
    assert!((at_203.code - PQ_203_NITS_CODE).abs() < 1e-5);
}

#[test]
fn excursions_and_nan_are_counted_separately() {
    let rgb = [[-0.1, 0.5, 0.5], [1.2, 1.2, 1.2], [f32::NAN, 0.5, 0.5]];
    let measured = measure(3, 1, Signal::Sdr, Depth::Ten, &rgb).expect("three pixels");
    assert_eq!(measured.samples, 2);
    assert_eq!(measured.invalid, 1);
    assert_eq!(measured.clipping.rgb[0].under, 1);
    assert_eq!(measured.clipping.rgb[0].over, 1);
    assert_eq!(measured.clipping.luma.over, 1);
    assert_eq!(measured.clipping.luma.under, 0);
}

#[test]
fn luma_weights_follow_the_signal_matrix() {
    let red = [[1.0, 0.0, 0.0]];
    let rec709 = measure(1, 1, Signal::Sdr, Depth::Eight, &red).expect("one pixel");
    let bt2020 = measure(1, 1, Signal::Pq, Depth::Ten, &red).expect("one pixel");
    assert_eq!(rec709.histogram[217], 1);
    assert_eq!(bt2020.histogram[269], 1);
}

#[test]
fn every_sample_lands_in_exactly_one_waveform_cell() {
    let rgb: Vec<[f32; 3]> = (0..64).map(|step| [step as f32 / 63.0; 3]).collect();
    let measured = measure(64, 1, Signal::Sdr, Depth::Eight, &rgb).expect("row");
    let waveform: u32 = measured.raster.waveform.iter().sum();
    let vectorscope: u32 = measured.raster.vectorscope.iter().sum();
    assert_eq!(waveform, measured.samples);
    assert_eq!(vectorscope, measured.samples);
    let last_column = 63 * DISPLAY / 64;
    assert_eq!(
        measured.raster.waveform[last_column * DISPLAY + DISPLAY - 1],
        1
    );
}

#[test]
fn source_and_rendered_scope_routes_preserve_signal_depth() {
    assert_eq!(
        decide(Target::Source(Subject::Picture(None))),
        Route::Analyze(Analysis {
            signal: Signal::Sdr,
            depth: Depth::Eight,
        })
    );
    assert_eq!(
        decide(Target::Source(Subject::Picture(Some(Signal::Pq)))),
        Route::Analyze(Analysis {
            signal: Signal::Pq,
            depth: Depth::Ten,
        })
    );
    assert_eq!(
        decide(Target::Program(Timeline::Hdr(Signal::Hlg))),
        Route::Analyze(Analysis {
            signal: Signal::Hlg,
            depth: Depth::Ten,
        })
    );
    assert_eq!(
        decide(Target::Clip(
            Subject::Picture(Some(Signal::Pq)),
            Timeline::Hdr(Signal::Hlg),
        )),
        Route::Analyze(Analysis {
            signal: Signal::Hlg,
            depth: Depth::Ten,
        })
    );
    assert_eq!(
        decide(Target::Program(Timeline::Unresolved)),
        Route::Unavailable(Reason::UnresolvedMaster)
    );
    assert_eq!(
        decide(Target::Program(Timeline::Mixed)),
        Route::Unavailable(Reason::MixedProgram)
    );
    assert_eq!(
        decide(Target::Simulation(Timeline::Hdr(Signal::Pq))),
        Route::Analyze(Analysis {
            signal: Signal::Sdr,
            depth: Depth::Eight,
        })
    );
    assert_eq!(
        decide(Target::Simulation(Timeline::Unresolved)),
        Route::Unavailable(Reason::UnresolvedMaster)
    );
}

#[test]
fn a_degraded_preview_invalidates_rendered_scopes_but_not_source_scopes() {
    let program = decide(Target::Program(Timeline::Sdr));
    let source = decide(Target::Source(Subject::Picture(None)));
    assert_eq!(
        guard_degraded_preview(program, Tap::Program, true),
        Route::Unavailable(Reason::PreviewDegraded)
    );
    assert_eq!(guard_degraded_preview(source, Tap::Source, true), source);
    assert_eq!(
        guard_degraded_preview(program, Tap::Program, false),
        program
    );
}

#[test]
fn scope_resolution_is_capped_for_extreme_sequence_aspects() {
    use super::plan::scope_size;
    use crate::model::{Project, Sequence};

    let project = Project {
        active_sequence_id: "main".into(),
        sequences: vec![Sequence {
            id: "main".into(),
            width: u32::MAX,
            height: 1,
            ..Default::default()
        }],
        ..Default::default()
    };
    let (width, height) = scope_size(&project).expect("bounded scope size");
    assert!(width > 0 && height > 0);
    assert!(width * height <= 1_048_576);
}

#[test]
fn earlier_seek_or_revision_has_a_different_identity() {
    let latest = Identity {
        tap: Tap::Program,
        sequence_id: "sequence-1".into(),
        revision: 3,
        time_us: 1_000,
        clip_id: None,
        plan_hash: 9,
        derived: None,
    };
    let seeked = Identity {
        time_us: 2_000,
        ..latest.clone()
    };
    let edited = Identity {
        revision: 4,
        ..latest.clone()
    };
    assert_eq!(latest.key(), latest.clone().key());
    assert_ne!(latest.key(), seeked.key());
    assert_ne!(latest.key(), edited.key());
}

#[test]
fn flattened_result_has_the_documented_length_and_header() {
    let rgb = [[0.5; 3]; 4];
    let measured = measure(2, 2, Signal::Pq, Depth::Ten, &rgb).expect("four pixels");
    let values = flatten(&measured);
    assert_eq!(values.len(), LEN);
    assert_eq!(values[2], 10);
    assert_eq!(values[5], 4);
    assert_eq!(values[15], super::measurement::Sampling::CpuReplay.code());
    assert_eq!(frame_index(2_000_000, (30, 1)), 60);
}

#[test]
fn a_software_fallback_is_flagged_in_the_sampling_slot_the_viewer_reads() {
    let rgb = [[0.5_f32; 3]; 4];
    let measured = measure_iter_with_sampling(
        2,
        2,
        Signal::Sdr,
        Depth::Eight,
        Sampling::SoftwareFallback,
        rgb,
    )
    .expect("four pixels");
    assert_eq!(flatten(&measured)[15], 3);
}

#[test]
fn rec709_red_target_matches_the_reference_chroma() {
    let red = chroma_targets(Signal::Sdr)
        .into_iter()
        .find(|target| target.name == "red")
        .expect("red target");
    assert!((red.cb + 0.114_57).abs() < 1e-4);
    assert!((red.cr - 0.5).abs() < 1e-12);
}
