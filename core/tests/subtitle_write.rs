use framewell_core::subtitle::write::{SidecarFormat, sidecar};
use framewell_core::subtitle::{Cue, Format, parse};

fn cue(start_us: i64, end_us: i64, text: &str) -> Cue {
    Cue {
        start_us,
        end_us,
        text: text.to_owned(),
    }
}

#[test]
fn srt_sidecar_round_trips_unicode_multiline_text_and_skips_empty_captions() {
    let cues = [
        cue(1_000_000, 2_500_000, "Selamat pagi, dunia!"),
        cue(3_000_000, 4_250_000, "春节快乐\n新年好"),
        cue(5_000_000, 6_000_000, "   "),
        cue(6_500_000, 8_000_000, "مرحبا 👋\nGood morning"),
    ];
    let text = sidecar(SidecarFormat::Srt, &cues);
    let parsed = parse(text.as_bytes(), Format::Srt).expect("sidecar should parse");
    assert_eq!(
        parsed.cues,
        vec![cues[0].clone(), cues[1].clone(), cues[3].clone()]
    );
    assert!(parsed.report.malformed.is_empty());
}

#[test]
fn webvtt_sidecar_escapes_markup_so_text_survives_reparsing() {
    let cues = [cue(1_000_000, 2_000_000, "Tom & Jerry <3 --> ok")];
    let text = sidecar(SidecarFormat::WebVtt, &cues);
    assert!(text.starts_with("WEBVTT\n\n"));
    let parsed = parse(text.as_bytes(), Format::WebVtt).expect("sidecar should parse");
    assert_eq!(parsed.cues, cues.to_vec());
    assert!(parsed.report.malformed.is_empty());
}
