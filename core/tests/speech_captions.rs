use framewell_core::speech::mel::{self, HOP, N_MELS};
use framewell_core::speech::segment::{ClipMap, timeline_spans, window_spans};
use framewell_core::speech::tokens::{EOT, TIMESTAMP_BEGIN};
use framewell_core::speech::vocab::Vocab;
use framewell_core::speech::windows::WINDOW_US;
use std::f64::consts::PI;

fn tone(hz: f64, seconds: usize) -> Vec<f32> {
    (0..seconds * 16_000)
        .map(|n| (2.0 * PI * hz * n as f64 / 16_000.0).sin() as f32)
        .collect()
}

#[test]
fn log_mel_of_a_tone_peaks_at_its_frequency() {
    let samples = tone(1000.0, 1);
    let mel = mel::log_mel(&samples);
    let frames = samples.len() / HOP;
    assert_eq!(mel.len(), N_MELS * frames);
    let column = frames / 2;
    let peak = (0..N_MELS)
        .max_by(|&a, &b| mel[a * frames + column].total_cmp(&mel[b * frames + column]))
        .expect("the filter bank is not empty");
    let centre = mel::bin_center_hz(peak).expect("the bin exists");
    assert!(
        (centre - 1000.0).abs() < 100.0,
        "peak centred at {centre} Hz"
    );
    let (low, high) = mel
        .iter()
        .fold((f32::MAX, f32::MIN), |(low, high), &value| {
            (low.min(value), high.max(value))
        });
    assert!(
        high - low <= 2.0 + 1e-4,
        "Whisper clamps the log range to 8 dB"
    );
}

#[test]
fn byte_level_pieces_join_into_utf8_text() {
    let vocab = Vocab::from_entries([("\u{0120}caf", 1), ("\u{00C3}", 2), ("\u{00A9}", 3)])
        .expect("the symbols are in the byte alphabet");
    assert_eq!(vocab.decode(&[1, 2, 3, EOT]), "café");
    assert!(Vocab::from_entries([("\u{2603}", 0)]).is_err());
}

#[test]
fn timestamp_pairs_become_clip_timed_cues() {
    let vocab = Vocab::from_entries([
        ("\u{0120}hello", 10),
        ("\u{0120}a", 12),
        ("\u{0120}b", 13),
        ("\u{0120}c", 14),
        ("\u{0120}d", 15),
    ])
    .expect("valid vocabulary");
    let stamp = |secs: f64| TIMESTAMP_BEGIN + (secs / 0.02) as u32;
    let map = ClipMap {
        start_us: 10_000_000,
        source_in_us: 2_000_000,
        duration_us: 20_000_000,
        speed: 2.0,
        speed_keys: Vec::new(),
    };
    let short = [stamp(0.0), 10, stamp(1.5), stamp(1.5), 10, stamp(3.0)];
    let cues = timeline_spans(window_spans(&short, &vocab, WINDOW_US), 2_000_000, &map);
    let texts: Vec<(i64, i64, &str)> = cues
        .iter()
        .map(|cue| (cue.start_us, cue.end_us, cue.text.as_str()))
        .collect();
    assert_eq!(
        texts,
        vec![
            (10_000_000, 10_750_000, "hello"),
            (10_750_000, 11_500_000, "hello")
        ]
    );
    let long = [stamp(0.0), 12, 13, 14, 15, stamp(12.0)];
    let split = timeline_spans(window_spans(&long, &vocab, WINDOW_US), 2_000_000, &map);
    let parts: Vec<(i64, i64, &str)> = split
        .iter()
        .map(|cue| (cue.start_us, cue.end_us, cue.text.as_str()))
        .collect();
    assert_eq!(
        parts,
        vec![
            (10_000_000, 13_000_000, "a b"),
            (13_000_000, 16_000_000, "c d")
        ]
    );
}
