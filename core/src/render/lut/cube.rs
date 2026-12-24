use super::{Lut3d, LutError, MAX_CUBE_BYTES, MAX_SIZE, MIN_SIZE};

const BOM: char = '\u{feff}';

pub fn parse_cube(text: &str) -> Result<Lut3d, LutError> {
    if text.len() > MAX_CUBE_BYTES {
        return Err(LutError::TooLarge { bytes: text.len() });
    }
    let mut parser = CubeParser::default();
    for (index, raw) in text.trim_start_matches(BOM).lines().enumerate() {
        parser.line(raw.trim(), index + 1)?;
    }
    parser.finish()
}

#[derive(Default)]
struct CubeParser {
    size: Option<usize>,
    rgb: Vec<f32>,
}

impl CubeParser {
    fn line(&mut self, line: &str, line_no: usize) -> Result<(), LutError> {
        if line.is_empty() || line.starts_with('#') {
            Ok(())
        } else if is_keyword_line(line) {
            self.keyword(line, line_no)
        } else {
            self.entry(line, line_no)
        }
    }

    fn keyword(&mut self, line: &str, line_no: usize) -> Result<(), LutError> {
        let (name, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        match name {
            "TITLE" => Ok(()),
            "DOMAIN_MIN" => check_domain(rest, 0.0, line_no),
            "DOMAIN_MAX" => check_domain(rest, 1.0, line_no),
            "LUT_3D_SIZE" => self.set_size(rest, line_no),
            _ => Err(LutError::UnsupportedKeyword { line: line_no }),
        }
    }

    fn set_size(&mut self, rest: &str, line_no: usize) -> Result<(), LutError> {
        if self.size.is_some() {
            return Err(LutError::Malformed { line: line_no });
        }
        let size = rest
            .trim()
            .parse::<usize>()
            .map_err(|_| LutError::Malformed { line: line_no })?;
        if !(MIN_SIZE..=MAX_SIZE).contains(&size) {
            return Err(LutError::SizeOutOfRange { size });
        }
        self.size = Some(size);
        Ok(())
    }

    fn entry(&mut self, line: &str, line_no: usize) -> Result<(), LutError> {
        let expected = expected_entries(self.size.ok_or(LutError::MissingSize)?);
        if self.rgb.len() / 3 == expected {
            return Err(LutError::EntryCount {
                expected,
                found: expected + 1,
            });
        }
        self.rgb.extend(parse_triple(line, line_no)?);
        Ok(())
    }

    fn finish(self) -> Result<Lut3d, LutError> {
        let size = self.size.ok_or(LutError::MissingSize)?;
        let expected = expected_entries(size);
        let found = self.rgb.len() / 3;
        if found != expected {
            return Err(LutError::EntryCount { expected, found });
        }
        let lut = Lut3d {
            size,
            rgb: self.rgb,
        };
        Ok(if size == MAX_SIZE { halve(&lut) } else { lut })
    }
}

fn halve(lut: &Lut3d) -> Lut3d {
    let size = lut.size / 2 + 1;
    let mut rgb = Vec::with_capacity(expected_entries(size) * 3);
    for blue in (0..lut.size).step_by(2) {
        for green in (0..lut.size).step_by(2) {
            for red in (0..lut.size).step_by(2) {
                let entry = ((blue * lut.size + green) * lut.size + red) * 3;
                rgb.extend_from_slice(&lut.rgb[entry..entry + 3]);
            }
        }
    }
    Lut3d { size, rgb }
}

fn is_keyword_line(line: &str) -> bool {
    let first = line.split_whitespace().next().unwrap_or_default();
    first.starts_with(|c: char| c.is_ascii_alphabetic()) && first.parse::<f32>().is_err()
}

fn expected_entries(size: usize) -> usize {
    size * size * size
}

fn check_domain(rest: &str, bound: f32, line_no: usize) -> Result<(), LutError> {
    if parse_triple(rest, line_no)? == [bound; 3] {
        Ok(())
    } else {
        Err(LutError::UnsupportedDomain { line: line_no })
    }
}

fn parse_triple(text: &str, line_no: usize) -> Result<[f32; 3], LutError> {
    let mut tokens = text.split_whitespace();
    let (Some(r), Some(g), Some(b), None) =
        (tokens.next(), tokens.next(), tokens.next(), tokens.next())
    else {
        return Err(LutError::Malformed { line: line_no });
    };
    Ok([
        parse_finite(r, line_no)?,
        parse_finite(g, line_no)?,
        parse_finite(b, line_no)?,
    ])
}

fn parse_finite(token: &str, line_no: usize) -> Result<f32, LutError> {
    token
        .parse::<f32>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or(LutError::Malformed { line: line_no })
}
