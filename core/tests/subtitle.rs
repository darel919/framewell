use std::collections::BTreeSet;

use framewell_core::subtitle::{Cue, Format, Malformed, Parsed, Reason, SubtitleError, parse};

const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_CUES: usize = 50_000;

fn parse_ok(bytes: &[u8], format: Format) -> Parsed {
    parse(bytes, format).expect("subtitle text should parse")
}

fn cue(start_us: i64, end_us: i64, text: &str) -> Cue {
    Cue {
        start_us,
        end_us,
        text: text.to_owned(),
    }
}

fn styles(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn malformed(index: usize, reason: Reason) -> Malformed {
    Malformed { index, reason }
}

fn utf16(text: &str, big_endian: bool) -> Vec<u8> {
    let mut bytes = if big_endian {
        vec![0xFE, 0xFF]
    } else {
        vec![0xFF, 0xFE]
    };
    for unit in text.encode_utf16() {
        let pair = if big_endian {
            unit.to_be_bytes()
        } else {
            unit.to_le_bytes()
        };
        bytes.extend(pair);
    }
    bytes
}

#[test]
fn srt_with_utf8_bom_and_crlf_keeps_indonesian_text() {
    let text = "1\r\n00:00:01,000 --> 00:00:02,500\r\nSelamat pagi, dunia!\r\n\r\n2\r\n00:00:03,000 --> 00:00:04,000\r\nApa kabar?\r\n";
    let bytes = [b"\xEF\xBB\xBF".as_slice(), text.as_bytes()].concat();
    let parsed = parse_ok(&bytes, Format::Srt);
    assert_eq!(
        parsed.cues,
        vec![
            cue(1_000_000, 2_500_000, "Selamat pagi, dunia!"),
            cue(3_000_000, 4_000_000, "Apa kabar?"),
        ]
    );
    assert!(parsed.report.malformed.is_empty());
}

#[test]
fn webvtt_keeps_cjk_text_and_reports_cue_settings() {
    let text = "WEBVTT\n\nintro\n00:00.500 --> 00:02.000 align:start position:10%\n字幕のテスト\n\n00:02.500 --> 00:04.000\n中文字幕 한국어\n";
    let parsed = parse_ok(text.as_bytes(), Format::WebVtt);
    assert_eq!(
        parsed.cues,
        vec![
            cue(500_000, 2_000_000, "字幕のテスト"),
            cue(2_500_000, 4_000_000, "中文字幕 한국어"),
        ]
    );
    assert_eq!(
        parsed.report.unsupported_styles,
        styles(&["WebVTT cue setting align", "WebVTT cue setting position"])
    );
}

#[test]
fn ass_keeps_rtl_text_strips_overrides_and_reports_bad_events() {
    let text = r#"[Script Info]
Title: test
[V4+ Styles]
Format: Name, Fontname, Fontsize
Style: Default,Arial,40
[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
Dialogue: 0,0:00:01.00,0:00:03.50,Default,,0,0,0,,{\an8\pos(320,40)}مرحبا بالعالم\Nسطر ثان
Dialogue: 0,0:00:07.00
Comment: 0,0:00:04.00,0:00:05.00,Default,,0,0,0,,ignored
Dialogue: 0,0:00:05.00,0:00:06.00,Default,,0,0,0,,Hi, there, commas kept
"#;
    let parsed = parse_ok(text.as_bytes(), Format::AssSsa);
    assert_eq!(
        parsed.cues,
        vec![
            cue(1_000_000, 3_500_000, "مرحبا بالعالم\nسطر ثان"),
            cue(5_000_000, 6_000_000, "Hi, there, commas kept"),
        ]
    );
    assert_eq!(
        parsed.report.malformed,
        vec![malformed(2, Reason::BadEvent)]
    );
    assert_eq!(
        parsed.report.unsupported_styles,
        styles(&[
            "ASS override \\an",
            "ASS override \\pos",
            "ASS style Default"
        ])
    );
}

#[test]
fn ttml_handles_emoji_breaks_entities_and_offset_times() {
    let text = r##"<?xml version="1.0" encoding="UTF-8"?>
<tt xmlns="http://www.w3.org/ns/ttml" xmlns:tts="http://www.w3.org/ns/ttml#styling">
  <head><styling><style xml:id="s1" tts:color="yellow"/></styling></head>
  <body><div>
    <p begin="00:00:01.000" end="00:00:02.000" style="s1" tts:textAlign="center">Halo 👋 &amp; selamat<br/><span>🎬 &lt;tag&gt;</span></p>
    <p begin="2.5s" dur="500ms">Second</p>
  </div></body>
</tt>"##;
    let parsed = parse_ok(text.as_bytes(), Format::Ttml);
    assert_eq!(
        parsed.cues,
        vec![
            cue(1_000_000, 2_000_000, "Halo 👋 & selamat\n🎬 <tag>"),
            cue(2_500_000, 3_000_000, "Second"),
        ]
    );
    assert_eq!(
        parsed.report.unsupported_styles,
        styles(&[
            "TTML style",
            "TTML style reference",
            "TTML tts:color",
            "TTML tts:textAlign",
        ])
    );
}

#[test]
fn overlapping_cues_are_retained_in_source_order() {
    let text = "1\n00:00:01,000 --> 00:00:04,000\nFirst line\n\n2\n00:00:02,000 --> 00:00:03,000\nOverlapping line\n";
    let parsed = parse_ok(text.as_bytes(), Format::Srt);
    assert_eq!(
        parsed.cues,
        vec![
            cue(1_000_000, 4_000_000, "First line"),
            cue(2_000_000, 3_000_000, "Overlapping line"),
        ]
    );
    assert!(parsed.report.malformed.is_empty());
}

#[test]
fn malformed_cues_are_reported_and_valid_cues_survive() {
    let text = "1\n00:00:61,000 --> 00:00:62,000\nseconds out of range\n\n\
        2\n00:00:05,000 --> 00:00:04,000\nend before start\n\n\
        3\n00:00:06,000 --> 00:00:07,000\n\n\
        4\n00:00:08,000 -> 00:00:09,000\narrow typo\n\n\
        5\n00:00:10,000 --> 00:00:11,000\nValid\n";
    let parsed = parse_ok(text.as_bytes(), Format::Srt);
    assert_eq!(parsed.cues, vec![cue(10_000_000, 11_000_000, "Valid")]);
    assert_eq!(
        parsed.report.malformed,
        vec![
            malformed(1, Reason::BadTimestamp),
            malformed(2, Reason::EndNotAfterStart),
            malformed(3, Reason::EmptyText),
            malformed(4, Reason::MissingTiming),
        ]
    );
}

#[test]
fn utf16_with_byte_order_mark_decodes_in_both_byte_orders() {
    let text = "1\n00:00:01,000 --> 00:00:02,000\nTerima kasih 🙏\n";
    let expected = [cue(1_000_000, 2_000_000, "Terima kasih 🙏")];
    for big_endian in [false, true] {
        let parsed = parse_ok(&utf16(text, big_endian), Format::Srt);
        assert_eq!(parsed.cues, expected);
    }
}

#[test]
fn undecodable_input_is_an_explicit_error() {
    let without_bom = utf16("1\n00:00:01,000 --> 00:00:02,000\nx\n", false)[2..].to_vec();
    let cases: [(Vec<u8>, &str); 4] = [
        (vec![0x31, 0xFF, 0x0A], "input is not valid UTF-8"),
        (
            vec![0xFF, 0xFE, 0x41],
            "UTF-16 input has an odd number of bytes",
        ),
        (
            vec![0xFF, 0xFE, 0x00, 0xD8],
            "UTF-16 input has an unpaired surrogate",
        ),
        (
            without_bom,
            "text contains NUL bytes, UTF-16 without a byte order mark is not supported",
        ),
    ];
    for (bytes, reason) in cases {
        assert_eq!(
            parse(&bytes, Format::Srt),
            Err(SubtitleError::Undecodable(reason))
        );
    }
}

#[test]
fn markup_is_stripped_and_entities_stay_plain_text() {
    let text = "1\n00:00:01,000 --> 00:00:02,000\n<script>alert(1)</script> &lt;i&gt;x&lt;/i&gt; &amp; &#x1F600; &#128512;\n";
    let parsed = parse_ok(text.as_bytes(), Format::Srt);
    assert_eq!(
        parsed.cues,
        vec![cue(1_000_000, 2_000_000, "alert(1) <i>x</i> & 😀 😀")]
    );
}

#[test]
fn size_and_cue_count_limits_are_enforced() {
    let oversized = vec![b'\n'; MAX_BYTES + 1];
    assert_eq!(
        parse(&oversized, Format::Srt),
        Err(SubtitleError::TooLarge {
            bytes: MAX_BYTES + 1
        })
    );

    let cue_block = "1\n00:00:00,000 --> 00:00:01,000\nx\n\n";
    let at_limit = cue_block.repeat(MAX_CUES);
    assert_eq!(
        parse_ok(at_limit.as_bytes(), Format::Srt).cues.len(),
        MAX_CUES
    );

    let over_limit = cue_block.repeat(MAX_CUES + 1);
    assert_eq!(
        parse(over_limit.as_bytes(), Format::Srt),
        Err(SubtitleError::TooManyCues { limit: MAX_CUES })
    );
}

#[test]
fn missing_webvtt_header_and_bad_ttml_nesting_are_document_errors() {
    assert_eq!(
        parse(b"00:00.000 --> 00:01.000\nHi\n", Format::WebVtt),
        Err(SubtitleError::InvalidDocument {
            format: Format::WebVtt,
            reason: "missing WEBVTT header",
        })
    );
    assert_eq!(
        parse(b"<tt><p begin=\"0s\" end=\"1s\"></tt>", Format::Ttml),
        Err(SubtitleError::InvalidDocument {
            format: Format::Ttml,
            reason: "element nesting is mismatched",
        })
    );
}

#[test]
fn adversarial_input_returns_without_panicking() {
    let inputs = [
        "&",
        "<",
        "<<<>>>",
        "&é;é&#;&#x;&#xD800;&#99999999999;",
        "WEBVTT\n\n-->",
        "1\n-->\n",
        "1\n00:00:01,000 --> 00:00:02,000 {",
        "[Events]\nFormat: Start, End, Text\nDialogue: 1:2:3.4,x,{\\",
        "[Events]\nFormat: Start, Text\nDialogue: 0,1",
        "<tt><p begin=\"1\" end=\"2\">x</tt>",
        "<tt><p></p",
        "<tt><![CDATA[x",
        "<tt><!-- x",
        "<tt a=\"1\" b='2'/>",
        "<tt><p begin=\"99999999999999999999h\" end=\"1s\">x</p></tt>",
        "<tt><p begin=\"0\" dur=\"9223372036854775807ms\">x</p></tt>",
    ];
    for input in inputs {
        for format in [Format::Srt, Format::WebVtt, Format::AssSsa, Format::Ttml] {
            let _ = parse(input.as_bytes(), format);
        }
    }
}
