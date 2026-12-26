use super::tests::{Library, locate, project, render};
use super::*;
use crate::compositor::fade_gain;
use crate::model::Keyframe;
use crate::retime::speed_curve;
use std::collections::HashMap;
use std::f64::consts::TAU;

const SECOND: usize = RATE as usize;

fn library(signal: Vec<f32>) -> Library {
    Library(HashMap::from([("sound.wav".to_owned(), signal)]))
}

fn burst(from_s: f64, length_s: f64, total_s: f64) -> Vec<f32> {
    (0..(total_s * RATE as f64) as usize)
        .map(|i| {
            let at = i as f64 / RATE as f64;
            let inside = (from_s..from_s + length_s).contains(&at);
            if inside {
                (TAU * 1_000.0 * at).sin() as f32 * 0.8
            } else {
                0.0
            }
        })
        .collect()
}

fn tone(hertz: f64, seconds: usize) -> Vec<f32> {
    (0..seconds * SECOND)
        .map(|i| (TAU * hertz * i as f64 / RATE as f64).sin() as f32 * 0.5)
        .collect()
}

fn onset(signal: &[f32]) -> i64 {
    signal.iter().position(|v| v.abs() > 0.1).unwrap() as i64
}

fn crossings_per_second(signal: &[f32]) -> f64 {
    let crossings = signal
        .windows(2)
        .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
        .count();
    crossings as f64 * RATE as f64 / signal.len() as f64
}

fn sped_up(speed: f32, preserve_pitch: bool) -> Project {
    let mut project = project();
    let clip = &mut project.sequences[0].tracks[0].clips[0];
    clip.duration_us = 1_000_000;
    clip.speed = speed;
    clip.preserve_pitch = preserve_pitch;
    project
}

#[test]
fn a_double_speed_clip_lands_its_sound_on_the_retimed_frame() {
    let project = sped_up(2.0, true);
    let out = render(&project, (0, 1_000_000), &library(burst(1.0, 0.1, 3.0)));
    assert_eq!(out.len(), SECOND);
    assert!((onset(&out) - 24_000).abs() <= 480);
}

#[test]
fn mixing_from_the_middle_of_a_retimed_clip_opens_the_source_at_the_integral() {
    let project = sped_up(2.0, true);
    let out = render(
        &project,
        (250_000, 1_000_000),
        &library(burst(1.0, 0.1, 3.0)),
    );
    assert!((onset(&out) - 12_000).abs() <= 480);
}

#[test]
fn a_speed_ramp_follows_the_retime_integral() {
    let mut project = sped_up(1.0, true);
    let clip = &mut project.sequences[0].tracks[0].clips[0];
    clip.speed_keys = vec![
        Keyframe {
            time_us: 0,
            value: 1.0,
            ..Keyframe::default()
        },
        Keyframe {
            time_us: 1_000_000,
            value: 3.0,
            ..Keyframe::default()
        },
    ];
    let expected = frame(speed_curve(clip).timeline_for_source(1_000_000));
    let out = render(&project, (0, 1_000_000), &library(burst(1.0, 0.1, 4.0)));
    assert!(
        (onset(&out) - expected).abs() <= 960,
        "{} vs {expected}",
        onset(&out)
    );
}

#[test]
fn the_pitch_flag_chooses_between_stretching_and_resampling() {
    let signal = tone(440.0, 3);
    let kept = render(
        &sped_up(2.0, true),
        (0, 1_000_000),
        &library(signal.clone()),
    );
    let shifted = render(&sped_up(2.0, false), (0, 1_000_000), &library(signal));
    assert!((crossings_per_second(&kept[4_000..44_000]) - 440.0).abs() < 15.0);
    assert!((crossings_per_second(&shifted[4_000..44_000]) - 880.0).abs() < 30.0);
}

#[test]
fn gain_pan_and_fades_follow_the_timeline_at_any_speed() {
    let mut project = sped_up(2.0, false);
    project.sequences[0].tracks[0].pan = 1.0;
    let clip = &mut project.sequences[0].tracks[0].clips[0];
    clip.gain_db = -6.0;
    clip.fade_in_us = 400_000;
    clip.fade_out_us = 400_000;
    let clip = clip.clone();
    let gain = 10f32.powf(-6.0 / 20.0);
    let files = library(vec![0.5; 3 * SECOND]);
    let mut mixdown = Mixdown::new(&project, 0, 1_000_000, &locate).unwrap();
    let mut block = vec![0.0; BLOCK as usize * 2];
    for start in (0..mixdown.frames()).step_by(BLOCK as usize) {
        let end = (start + BLOCK).min(mixdown.frames());
        block.fill(0.0);
        mixdown.mix(&files, start, end, &mut block).unwrap();
        for index in [0, (end - start - 1) as usize / 2] {
            let at = time(start + index as i64);
            let expected = 0.5 * gain * fade_gain(&clip, at);
            assert_eq!(block[index * 2], 0.0);
            assert!((block[index * 2 + 1] - expected).abs() < 1e-3);
        }
    }
}

#[test]
fn a_clip_that_outruns_its_source_is_reported() {
    let project = sped_up(2.0, true);
    let mut mixdown = Mixdown::new(&project, 0, 1_000_000, &locate).unwrap();
    let files = library(vec![0.5; SECOND / 4]);
    let mut block = vec![0.0; BLOCK as usize * 2];
    let failed = (0..mixdown.frames()).step_by(BLOCK as usize).any(|start| {
        mixdown
            .mix(&files, start, start + BLOCK, &mut block)
            .is_err()
    });
    assert!(failed);
}
