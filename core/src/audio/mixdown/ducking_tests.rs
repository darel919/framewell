use super::ducking::gain_at;
use super::tests::{Library, project, render};
use super::*;
use crate::audio::ducking_gain;
use crate::model::{Clip, Ducking, Media, MediaKind, Track, TrackKind};
use std::collections::HashMap;

const SECOND: usize = RATE as usize;
const LOUD: f32 = 0.5;

fn ducking() -> Ducking {
    Ducking {
        source_track_id: "voice".into(),
        ..Ducking::default()
    }
}

fn ducked(voice_speed: f32) -> Project {
    let mut project = project();
    project.media.push(Media {
        id: "voice".into(),
        uri: "voice.wav".into(),
        kind: MediaKind::Audio,
        has_audio: true,
        ..Media::default()
    });
    let music = &mut project.sequences[0].tracks[0];
    music.clips[0].duration_us = 3_000_000;
    music.ducking = Some(ducking());
    project.sequences[0].tracks.push(Track {
        id: "voice".into(),
        kind: TrackKind::Audio,
        mute: true,
        clips: vec![Clip {
            id: "v".into(),
            media_id: Some("voice".into()),
            duration_us: 1_000_000,
            speed: voice_speed,
            ..Clip::default()
        }],
        ..Track::default()
    });
    project
}

fn library(voice: Vec<f32>) -> Library {
    Library(HashMap::from([
        ("sound.wav".to_owned(), vec![LOUD; 3 * SECOND]),
        ("voice.wav".to_owned(), voice),
    ]))
}

fn voice(loud_windows: usize, total_s: usize) -> Vec<f32> {
    let loud = loud_windows * 480;
    (0..total_s * SECOND)
        .map(|i| if i < loud { LOUD } else { 0.0 })
        .collect()
}

fn expected_gains(loud_windows: usize) -> Vec<f32> {
    let level = 20.0 * LOUD.log10();
    let decibels: Vec<f32> = (0..300)
        .map(|i| if i < loud_windows { level } else { -120.0 })
        .collect();
    ducking_gain(&decibels, 10, &ducking())
}

fn assert_follows(out: &[f32], gains: &[f32], from_frame: usize) {
    for index in (0..out.len()).step_by(997) {
        let at = time((from_frame + index) as i64);
        let expected = LOUD * gain_at(gains, at);
        assert!(
            (out[index] - expected).abs() < 2e-3,
            "{index}: {} vs {expected}",
            out[index]
        );
    }
}

#[test]
fn the_music_dips_under_the_voice_and_recovers_on_the_ducking_envelope() {
    let out = render(&ducked(1.0), (0, 3_000_000), &library(voice(100, 1)));
    let gains = expected_gains(100);
    assert_follows(&out, &gains, 0);
    assert!((out[24_000] - LOUD * 0.25).abs() < 0.01);
    assert!(out[SECOND * 3 - 1] > LOUD * 0.9);
}

#[test]
fn a_sped_up_voice_ducks_only_while_its_retimed_sound_plays() {
    let out = render(&ducked(2.0), (0, 3_000_000), &library(voice(100, 2)));
    assert_follows(&out, &expected_gains(50), 0);
}

#[test]
fn mixing_from_the_middle_keeps_the_envelope_of_the_full_mix() {
    let files = library(voice(100, 1));
    let full = render(&ducked(1.0), (0, 3_000_000), &files);
    let part = render(&ducked(1.0), (1_200_000, 3_000_000), &files);
    for index in (0..part.len()).step_by(997) {
        assert!((part[index] - full[index + 57_600]).abs() < 5e-3);
    }
}

#[test]
fn the_voice_source_is_opened_for_analysis() {
    let mixdown = Mixdown::new(&ducked(1.0), 0, 3_000_000, &super::tests::locate).unwrap();
    assert_eq!(
        mixdown.uris(),
        vec!["sound.wav".to_owned(), "voice.wav".to_owned()]
    );
}

#[test]
fn gain_is_interpolated_between_ducking_windows() {
    let gains = [1.0, 0.5, 0.0];
    assert_eq!(gain_at(&gains, 0), 1.0);
    assert!((gain_at(&gains, 5_000) - 0.75).abs() < 1e-6);
    assert!((gain_at(&gains, 15_000) - 0.25).abs() < 1e-6);
    assert_eq!(gain_at(&gains, 30_000), 1.0);
    assert_eq!(gain_at(&gains, -1), 1.0);
}
