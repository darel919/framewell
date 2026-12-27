use super::{Lut3d, LutDomain, LutError, MAX_CUBE_BYTES, MAX_SIZE, MIN_SIZE};

const BOM: char = '\u{feff}';

pub(super) struct CubeFile {
    pub lut: Lut3d,
    pub domain_declared: bool,
}

pub fn parse_cube(text: &str) -> Result<Lut3d, LutError> {
    let lut = parse_cube_file(text)?.lut;
    if lut.domain == LutDomain::UNIT {
        Ok(lut)
    } else {
        Ok(lut.resampled(lut.size, LutDomain::UNIT))
    }
}

pub fn parse_cube_with_domain(text: &str) -> Result<Lut3d, LutError> {
    parse_cube_file(text).map(|file| file.lut)
}

pub(super) fn parse_cube_file(text: &str) -> Result<CubeFile, LutError> {
    if text.len() > MAX_CUBE_BYTES {
        return Err(LutError::TooLarge { bytes: text.len() });
    }
    let mut parser = CubeParser::new();
    for (index, raw) in text.trim_start_matches(BOM).lines().enumerate() {
        parser.line(raw.trim(), index + 1)?;
    }
    parser.finish()
}

struct CubeParser {
    size: Option<usize>,
    rgb: Vec<f32>,
    domain: LutDomain,
    domain_declared: bool,
}

impl CubeParser {
    fn new() -> Self {
        Self {
            size: None,
            rgb: Vec::new(),
            domain: LutDomain::UNIT,
            domain_declared: false,
        }
    }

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
            "DOMAIN_MIN" => self.set_domain_min(rest, line_no),
            "DOMAIN_MAX" => self.set_domain_max(rest, line_no),
            "LUT_3D_INPUT_RANGE" => self.set_input_range(rest, line_no),
            "LUT_3D_SIZE" => self.set_size(rest, line_no),
            "LUT_1D_SIZE" => Err(LutError::OneDimensional { line: line_no }),
            _ => Err(LutError::UnsupportedKeyword { line: line_no }),
        }
    }

    fn set_domain_min(&mut self, rest: &str, line_no: usize) -> Result<(), LutError> {
        self.domain.min = parse_values::<3>(rest, line_no)?;
        self.domain_declared = true;
        Ok(())
    }

    fn set_domain_max(&mut self, rest: &str, line_no: usize) -> Result<(), LutError> {
        self.domain.max = parse_values::<3>(rest, line_no)?;
        self.domain_declared = true;
        Ok(())
    }

    fn set_input_range(&mut self, rest: &str, line_no: usize) -> Result<(), LutError> {
        let [low, high] = parse_values::<2>(rest, line_no)?;
        self.domain = LutDomain {
            min: [low; 3],
            max: [high; 3],
        };
        self.domain_declared = true;
        Ok(())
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
        self.rgb.extend(parse_values::<3>(line, line_no)?);
        Ok(())
    }

    fn finish(self) -> Result<CubeFile, LutError> {
        let size = self.size.ok_or(LutError::MissingSize)?;
        let expected = expected_entries(size);
        let found = self.rgb.len() / 3;
        if found != expected {
            return Err(LutError::EntryCount { expected, found });
        }
        if !self.domain.is_valid() {
            return Err(LutError::DegenerateDomain);
        }
        Ok(CubeFile {
            lut: Lut3d {
                size,
                rgb: self.rgb,
                domain: self.domain,
            },
            domain_declared: self.domain_declared,
        })
    }
}

fn is_keyword_line(line: &str) -> bool {
    let first = line.split_whitespace().next().unwrap_or_default();
    first.starts_with(|c: char| c.is_ascii_alphabetic()) && first.parse::<f32>().is_err()
}

fn expected_entries(size: usize) -> usize {
    size * size * size
}

fn parse_values<const N: usize>(text: &str, line_no: usize) -> Result<[f32; N], LutError> {
    let values = text
        .split_whitespace()
        .map(|token| parse_finite(token, line_no))
        .collect::<Result<Vec<f32>, LutError>>()?;
    values
        .try_into()
        .map_err(|_| LutError::Malformed { line: line_no })
}

fn parse_finite(token: &str, line_no: usize) -> Result<f32, LutError> {
    token
        .parse::<f32>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or(LutError::Malformed { line: line_no })
}
