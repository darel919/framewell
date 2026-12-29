use super::tests::{Library, locate, render};
use super::tone::{Tone, sample};
use super::{BLOCK, Mixdown, RATE, engine_mixes_all};
use crate::model::{Clip, ClipKind, Generator, Project, Track, TrackKind};
use std::collections::HashMap;
use std::f64::consts::TAU;

const TONE_START_US: i64 = 500_000;
const RANGE: (i64, i64) = (0, 2_000_000);

fn tone_project(reference_tone: bool) -> Project {
    let mut project = Project::default();
    project.sequences[0].tracks.push(Track {
        id: "v1".into(),
        kind: TrackKind::Video,
        clips: vec![Clip {
            id: "g".into(),
            kind: ClipKind::Generator,
            start_us: TONE_START_US,
            duration_us: 1_000_000,
            generator: Some(Generator {
                reference_tone,
                ..Generator::default()
            }),
            ..Clip::default()
        }],
        ..Track::default()
    });
    project
}

fn mix_left(project: &Project) -> Vec<f32> {
    render(project, RANGE, &Library(HashMap::new()))
}

#[test]
fn the_reference_tone_is_a_1_khz_sine_at_minus_20_dbfs_peak() {
    let mut output = vec![0.0; 2 * RATE as usize];
    Tone::new(0).fill(&mut output);
    let left: Vec<f32> = output.chunks(2).map(|frame| frame[0]).collect();
    let peak = left
        .iter()
        .fold(0.0f32, |peak, value| peak.max(value.abs()));
    assert!((peak - 0.1).abs() < 1e-6, "peak {peak}");
    for (index, value) in left.iter().enumerate() {
        let expected = 0.1 * (TAU * 1_000.0 * index as f64 / RATE as f64).sin();
        assert!((f64::from(*value) - expected).abs() < 1e-6, "frame {index}");
    }
    let crossings = left
        .windows(2)
        .filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0))
        .count();
    assert!(crossings.abs_diff(2_000) <= 1, "crossings {crossings}");
}

#[test]
fn the_reference_tone_is_continuous_across_mixing_blocks() {
    let frames = 4 * BLOCK as usize;
    let mut whole = vec![0.0; 2 * frames];
    Tone::new(1_234).fill(&mut whole);
    let mut blocked = vec![0.0; 2 * frames];
    let mut tone = Tone::new(1_234);
    for block in blocked.chunks_mut(2 * BLOCK as usize) {
        tone.fill(block);
    }
    assert_eq!(whole, blocked);
}

#[test]
fn a_tone_clip_is_mixed_for_its_own_range_when_it_is_the_only_audio() {
    let project = tone_project(true);
    assert!(engine_mixes_all(&project));
    let mixdown = Mixdown::new(&project, RANGE.0, RANGE.1, &locate).unwrap();
    assert!(mixdown.uris().is_empty());
    let left = mix_left(&project);
    assert_eq!(left.len(), 96_000);
    let start = (TONE_START_US * RATE / 1_000_000) as usize;
    assert!(left[..start].iter().all(|value| *value == 0.0));
    let end = start + RATE as usize;
    assert!(left[end..].iter().all(|value| *value == 0.0));
    for index in (start..end).step_by(997) {
        assert!(
            (left[index] - sample(index as i64)).abs() < 1e-7,
            "frame {index}"
        );
    }
}

#[test]
fn a_generator_without_the_reference_tone_adds_no_sound() {
    let project = tone_project(false);
    assert!(mix_left(&project).iter().all(|value| *value == 0.0));
}

#[test]
fn the_monitor_bypass_leaves_the_mixed_audio_unchanged() {
    let project = tone_project(true);
    let bypassed = crate::reference::route::bypassed(&project);
    assert_eq!(mix_left(&project), mix_left(&bypassed));
}
