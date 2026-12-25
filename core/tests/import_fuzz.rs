use framewell_core::subtitle::{Format, parse};

const FORMATS: [Format; 4] = [Format::Srt, Format::WebVtt, Format::AssSsa, Format::Ttml];
const ITERATIONS_PER_SEED: usize = 400;
const SYNTAX: &[u8] = b"<>&/:;,.-=\"'[]{}\\ \n\t0123456789aZ";

const SEEDS: [(Format, &str); 4] = [
    (
        Format::Srt,
        "1\r\n00:00:01,000 --> 00:00:02,500\r\nSelamat pagi, dunia!\r\n\r\n2\r\n00:00:03,000 --> 00:00:04,000\r\nApa kabar?\r\n",
    ),
    (
        Format::WebVtt,
        "WEBVTT\n\nintro\n00:00.500 --> 00:02.000 align:start position:10%\n字幕のテスト\n\n00:02.500 --> 00:04.000\n中文字幕 한국어\n",
    ),
    (
        Format::AssSsa,
        r"[Script Info]
Title: test
[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
Dialogue: 0,0:00:01.00,0:00:03.50,Default,,0,0,0,,{\an8}Hi\Nthere
Dialogue: 0,0:00:05.00,0:00:06.00,Default,,0,0,0,,Hi, there, commas kept
",
    ),
    (
        Format::Ttml,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<tt xmlns="http://www.w3.org/ns/ttml"><body><div><p begin="00:00:01.000" end="00:00:02.000">Halo &amp; <span>selamat</span></p><p begin="2.5s" dur="500ms">Second</p></div></body></tt>
"#,
    ),
];

struct Xorshift(u64);

impl Xorshift {
    fn step(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.step() % bound as u64) as usize
    }
}

fn mutate(bytes: &mut Vec<u8>, rng: &mut Xorshift) {
    let at = rng.below(bytes.len() + 1);
    let replacement = SYNTAX[rng.below(SYNTAX.len())];
    match rng.below(3) {
        0 => bytes.insert(at, replacement),
        1 if at < bytes.len() => {
            bytes.remove(at);
        }
        _ if at < bytes.len() => bytes[at] = replacement,
        _ => {}
    }
}

#[test]
fn truncated_and_mutated_documents_never_panic() {
    let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
    for (seed_format, seed) in SEEDS {
        let original = seed.as_bytes();
        assert!(parse(original, seed_format).is_ok(), "seed must be valid");
        for end in 0..=original.len() {
            for format in FORMATS {
                let _ = parse(&original[..end], format);
            }
        }
        for _ in 0..ITERATIONS_PER_SEED {
            let mut bytes = original.to_vec();
            for _ in 0..=rng.below(4) {
                mutate(&mut bytes, &mut rng);
            }
            for format in FORMATS {
                let _ = parse(&bytes, format);
            }
        }
    }
}

#[test]
fn ttml_truncated_before_its_root_closes_is_a_document_error() {
    let text = SEEDS[3].1;
    let root_close = text.rfind("</tt>").expect("seed closes its root");
    let body_start = text.find("<body>").expect("seed has a body");
    for end in body_start..root_close {
        assert!(
            parse(&text.as_bytes()[..end], Format::Ttml).is_err(),
            "prefix of {end} bytes should be rejected"
        );
    }
}
