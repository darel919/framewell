use super::*;
use std::f64::consts::TAU;

const RATE: f64 = 48_000.0;

struct Samples {
    chunks: Vec<Vec<f32>>,
}

impl Samples {
    fn mono(signal: impl Fn(usize) -> f32, frames: usize) -> Self {
        let stereo: Vec<f32> = (0..frames)
            .flat_map(|i| {
                let value = signal(i);
                [value, value]
            })
            .collect();
        Self {
            chunks: stereo.chunks(2048).rev().map(<[f32]>::to_vec).collect(),
        }
    }
}

impl Feed for Samples {
    fn next(&mut self) -> Result<Option<Vec<f32>>, String> {
        Ok(self.chunks.pop())
    }
}

fn constant(speed: f64) -> Integral {
    Box::new(move |frames| frames as f64 * speed)
}

fn render(feed: Samples, integral: Integral, preserve_pitch: bool, frames: usize) -> Vec<f32> {
    let mut retimer = Retimer::new(feed, 0, integral, preserve_pitch);
    let mut out = vec![0.0; frames * 2];
    for block in out.chunks_mut(2048) {
        retimer.fill(block).unwrap();
    }
    out.chunks(2).map(|frame| frame[0]).collect()
}

fn tone(hertz: f64) -> impl Fn(usize) -> f32 {
    move |i| (TAU * hertz * i as f64 / RATE).sin() as f32 * 0.5
}

fn crossings_per_second(signal: &[f32]) -> f64 {
    let crossings = signal
        .windows(2)
        .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
        .count();
    crossings as f64 * RATE / signal.len() as f64
}

fn burst_onset(signal: &[f32]) -> usize {
    signal.iter().position(|v| v.abs() > 0.1).unwrap()
}

fn burst(start: usize, length: usize) -> impl Fn(usize) -> f32 {
    let inner = tone(1_000.0);
    move |i| {
        if (start..start + length).contains(&i) {
            inner(i) * 2.0
        } else {
            0.0
        }
    }
}

#[test]
fn resampling_places_every_frame_at_the_integral_of_the_speed() {
    let ramp = Samples::mono(|i| i as f32 / 100_000.0, 100_000);
    let out = render(ramp, constant(2.0), false, 40_000);
    for index in [0usize, 1, 1_000, 20_000, 39_999] {
        assert!((out[index] - (2 * index) as f32 / 100_000.0).abs() < 1e-4);
    }
}

#[test]
fn resampling_follows_a_speed_ramp() {
    let ramp = Samples::mono(|i| i as f32 / 100_000.0, 100_000);
    let accelerating: Integral =
        Box::new(|frames| frames as f64 + frames as f64 * frames as f64 / 80_000.0);
    let out = render(ramp, accelerating, false, 40_000);
    for index in [5_000usize, 20_000, 39_000] {
        let expected = index as f64 + (index * index) as f64 / 80_000.0;
        assert!((out[index] as f64 - expected / 100_000.0).abs() < 1e-3);
    }
}

#[test]
fn resampling_without_pitch_preservation_shifts_the_pitch_with_speed() {
    let feed = Samples::mono(tone(440.0), 96_000);
    let out = render(feed, constant(2.0), false, 40_000);
    let measured = crossings_per_second(&out[4_000..36_000]);
    assert!((measured - 880.0).abs() < 880.0 * 0.03, "{measured}");
}

#[test]
fn stretching_keeps_the_pitch_at_double_speed() {
    let feed = Samples::mono(tone(440.0), 96_000);
    let out = render(feed, constant(2.0), true, 40_000);
    let measured = crossings_per_second(&out[4_000..36_000]);
    assert!((measured - 440.0).abs() < 440.0 * 0.03, "{measured}");
}

#[test]
fn stretching_keeps_the_pitch_at_half_speed() {
    let feed = Samples::mono(tone(300.0), 48_000);
    let out = render(feed, constant(0.5), true, 60_000);
    let measured = crossings_per_second(&out[6_000..54_000]);
    assert!((measured - 300.0).abs() < 300.0 * 0.03, "{measured}");
}

#[test]
fn stretching_keeps_picture_and_sound_in_sync() {
    let feed = Samples::mono(burst(48_000, 4_800), 144_000);
    let out = render(feed, constant(2.0), true, 60_000);
    let expected = 24_000i64;
    let onset = burst_onset(&out) as i64;
    assert!((onset - expected).abs() <= 480, "{onset}");
}

#[test]
fn stretching_follows_a_speed_ramp_in_sync() {
    let accelerating = || -> Integral {
        Box::new(|frames| frames as f64 + frames as f64 * frames as f64 / 96_000.0)
    };
    let source_at = |frames: f64| frames + frames * frames / 96_000.0;
    let target = 48_000.0;
    let output_frame = 96_000.0 * (-1.0 + (1.0 + 4.0 * target / 96_000.0f64).sqrt()) / 2.0;
    assert!((source_at(output_frame) - target).abs() < 1.0);
    let feed = Samples::mono(burst(target as usize, 2_400), 160_000);
    let out = render(feed, accelerating(), true, 70_000);
    let onset = burst_onset(&out) as f64;
    assert!(
        (onset - output_frame).abs() <= 480.0,
        "{onset} vs {output_frame}"
    );
}

#[test]
fn a_source_that_ends_early_is_reported() {
    let feed = Samples::mono(tone(440.0), 4_800);
    let mut retimer = Retimer::new(feed, 0, constant(2.0), true);
    let mut out = vec![0.0; 40_000];
    assert!(retimer.fill(&mut out).is_err());
}

#[test]
fn stretching_keeps_the_level_steady() {
    let feed = Samples::mono(tone(220.0), 144_000);
    let out = render(feed, constant(1.5), true, 80_000);
    let expected = 0.5 / 2f32.sqrt();
    for block in out[4_800..76_000].chunks(4_800) {
        let rms = (block.iter().map(|v| v * v).sum::<f32>() / block.len() as f32).sqrt();
        assert!((rms - expected).abs() < expected * 0.1, "{rms}");
    }
}
