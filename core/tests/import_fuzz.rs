use std::fs;
use std::path::{Path, PathBuf};

use framewell_core::jni_api::session::Session;
use framewell_core::render::parse_cube;
use framewell_core::store::ProjectStore;
use framewell_core::subtitle::{Format, parse};

const FORMATS: [Format; 4] = [Format::Srt, Format::WebVtt, Format::AssSsa, Format::Ttml];
const DEFAULT_ITERATIONS: u64 = 400;
const DEFAULT_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
const SYNTAX: &[u8] = b"<>&/:;,.-=\"'[]{}\\ \n\t0123456789aZ";
const CUBE_SEED: &str = "TITLE \"warm\"\nLUT_3D_SIZE 2\n0.0 0.0 0.0\n1.0 0.0 0.0\n0.0 1.0 0.0\n1.0 1.0 0.0\n0.0 0.0 1.0\n1.0 0.0 1.0\n0.0 1.0 1.0\n1.0 1.0 1.0\n";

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

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn iterations() -> usize {
    env_u64("FUZZ_ITERATIONS", DEFAULT_ITERATIONS) as usize
}

fn rng() -> Xorshift {
    Xorshift(env_u64("FUZZ_SEED", DEFAULT_SEED).max(1))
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

fn mutate_some(bytes: &mut Vec<u8>, rng: &mut Xorshift) {
    for _ in 0..=rng.below(4) {
        mutate(bytes, rng);
    }
}

fn scratch_root() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("framewell-fuzz-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn project_seed(dir: &Path) -> Vec<u8> {
    Session::open(dir, "Trip").expect("seed project");
    fs::read(dir.join("project.json")).expect("read seed project")
}

fn open_project_bytes(dir: &Path, bytes: &[u8]) {
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir).expect("create fuzz directory");
    fs::write(dir.join("project.json"), bytes).expect("write fuzz project");
    let _ = ProjectStore::open(dir);
}

#[test]
fn truncated_and_mutated_documents_never_panic() {
    let iterations = iterations();
    let mut rng = rng();
    for (seed_format, seed) in SEEDS {
        let original = seed.as_bytes();
        assert!(parse(original, seed_format).is_ok(), "seed must be valid");
        for end in 0..=original.len() {
            for format in FORMATS {
                let _ = parse(&original[..end], format);
            }
        }
        for _ in 0..iterations {
            let mut bytes = original.to_vec();
            mutate_some(&mut bytes, &mut rng);
            for format in FORMATS {
                let _ = parse(&bytes, format);
            }
        }
    }
}

#[test]
fn truncated_and_mutated_cube_luts_never_panic() {
    let original = CUBE_SEED.as_bytes();
    assert!(parse_cube(CUBE_SEED).is_ok(), "seed must be valid");
    for end in 0..=original.len() {
        let _ = parse_cube(&String::from_utf8_lossy(&original[..end]));
    }
    let mut rng = rng();
    for _ in 0..iterations() {
        let mut bytes = original.to_vec();
        mutate_some(&mut bytes, &mut rng);
        let _ = parse_cube(&String::from_utf8_lossy(&bytes));
    }
}

#[test]
fn truncated_and_mutated_project_files_never_panic() {
    let root = scratch_root();
    let original = project_seed(&root.join("seed"));
    let target = root.join("target");
    for end in 0..=original.len() {
        open_project_bytes(&target, &original[..end]);
    }
    let mut rng = rng();
    for _ in 0..iterations() {
        let mut bytes = original.clone();
        mutate_some(&mut bytes, &mut rng);
        open_project_bytes(&target, &bytes);
    }
    let _ = fs::remove_dir_all(&root);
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
