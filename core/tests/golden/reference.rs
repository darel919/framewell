use super::case::{Case, TOLERANCE};
use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::str::FromStr;

const REGENERATE: &str = "FRAMEWELL_GOLDEN_REGENERATE";
const REGENERATE_COMMAND: &str =
    "FRAMEWELL_GOLDEN_REGENERATE=1 cargo test -p framewell-core --test golden_frames";
const MAGIC: &str = "framewell-golden";

struct Stored {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 4]>,
}

pub fn regenerate_requested() -> bool {
    std::env::var(REGENERATE).is_ok_and(|value| value == "1")
}

pub fn check_stored(case: &Case, regenerate: bool) -> Result<(), String> {
    let path = reference_path(case.name);
    if regenerate {
        return std::fs::write(&path, encode(case))
            .map_err(|error| format!("{}: cannot write {}: {error}", case.name, path.display()));
    }
    let text = std::fs::read_to_string(&path).map_err(|error| {
        format!(
            "{}: no stored reference at {} ({error}); run `{REGENERATE_COMMAND}` and commit it",
            case.name,
            path.display()
        )
    })?;
    let stored = decode(case.name, &text)?;
    first_difference(case, &stored)
}

pub fn check_capture(case: &Case, path: &Path) -> Result<(), String> {
    let reference = std::fs::read_to_string(reference_path(case.name))
        .map_err(|error| format!("{}: cannot read reference: {error}", case.name))?;
    let stored = decode(case.name, &reference)?;
    let bytes = std::fs::read(path)
        .map_err(|error| format!("{}: cannot read {}: {error}", case.name, path.display()))?;
    let expected_len = stored.pixels.len() * 4;
    if bytes.len() != expected_len {
        return Err(format!(
            "{}: {} has {} bytes, expected {expected_len}",
            case.name,
            path.display(),
            bytes.len()
        ));
    }
    for (index, (pixel, expected)) in bytes.chunks_exact(4).zip(&stored.pixels).enumerate() {
        let actual = [pixel[0], pixel[1], pixel[2], pixel[3]];
        if differs(actual, *expected) {
            let (x, y) = (index % stored.width, index / stored.width);
            return Err(format!(
                "{}: {} pixel ({x}, {y}): captured {actual:?}, stored {expected:?}, tolerance {TOLERANCE} per channel",
                case.name,
                path.display()
            ));
        }
    }
    Ok(())
}

fn reference_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(format!("{name}.txt"))
}

fn encode(case: &Case) -> String {
    let (width, height) = (case.frame.width(), case.frame.height());
    let mut lines = vec![format!(
        "{MAGIC} {} {width} {height} tolerance {TOLERANCE}",
        case.name
    )];
    lines.extend((0..height).map(|y| {
        (0..width)
            .map(|x| {
                format!(
                    "{:08x}",
                    u32::from_be_bytes(quantize(case.frame.pixel(x, y)))
                )
            })
            .collect::<Vec<_>>()
            .join(" ")
    }));
    lines.join("\n") + "\n"
}

fn quantize(pixel: [f32; 4]) -> [u8; 4] {
    pixel.map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn decode(name: &str, text: &str) -> Result<Stored, String> {
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default();
    let (width, height) = parse_header(name, header)?;
    let pixels = lines
        .flat_map(str::split_whitespace)
        .map(parse_pixel)
        .collect::<Result<Vec<[u8; 4]>, String>>()?;
    if pixels.len() != width * height {
        return Err(format!(
            "{name}: stored reference has {} pixels, expected {}",
            pixels.len(),
            width * height
        ));
    }
    Ok(Stored {
        width,
        height,
        pixels,
    })
}

fn parse_header(name: &str, header: &str) -> Result<(usize, usize), String> {
    let fields: Vec<&str> = header.split_whitespace().collect();
    let [magic, found, width, height, keyword, tolerance] = fields.as_slice() else {
        return Err(format!("{name}: malformed stored header {header:?}"));
    };
    if *magic != MAGIC || *found != name || *keyword != "tolerance" {
        return Err(format!("{name}: stored header does not match: {header:?}"));
    }
    let recorded: u8 = parse_field(name, tolerance)?;
    if recorded != TOLERANCE {
        return Err(format!(
            "{name}: stored tolerance {recorded} differs from {TOLERANCE}; regenerate"
        ));
    }
    Ok((parse_field(name, width)?, parse_field(name, height)?))
}

fn parse_field<T>(name: &str, field: &str) -> Result<T, String>
where
    T: FromStr,
    T::Err: Display,
{
    field
        .parse()
        .map_err(|error| format!("{name}: bad header field {field:?}: {error}"))
}

fn parse_pixel(token: &str) -> Result<[u8; 4], String> {
    if token.len() != 8 {
        return Err(format!("bad pixel {token:?}"));
    }
    u32::from_str_radix(token, 16)
        .map(u32::to_be_bytes)
        .map_err(|error| format!("bad pixel {token:?}: {error}"))
}

fn first_difference(case: &Case, stored: &Stored) -> Result<(), String> {
    let (width, height) = (case.frame.width(), case.frame.height());
    if (width, height) != (stored.width, stored.height) {
        return Err(format!(
            "{}: stored {}x{} but rendered {width}x{height}",
            case.name, stored.width, stored.height
        ));
    }
    for (index, expected) in stored.pixels.iter().enumerate() {
        let (x, y) = (index % width, index / width);
        let actual = quantize(case.frame.pixel(x, y));
        if differs(actual, *expected) {
            return Err(format!(
                "{}: first differing pixel at ({x}, {y}): rendered {actual:?}, stored {expected:?}, tolerance {TOLERANCE} per channel",
                case.name
            ));
        }
    }
    Ok(())
}

fn differs(actual: [u8; 4], expected: [u8; 4]) -> bool {
    actual
        .into_iter()
        .zip(expected)
        .any(|(a, b)| a.abs_diff(b) > TOLERANCE)
}
