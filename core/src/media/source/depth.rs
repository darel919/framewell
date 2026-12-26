use super::track::bit_depth;

pub fn probe(mime: &str, profile: Option<i32>, config: &[u8]) -> Option<u8> {
    let parsed = match mime {
        "video/hevc" => hevc(config),
        "video/avc" => avc(config),
        "video/av01" if config.first() == Some(&0x81) => Some(match config.get(2)? & 0x60 {
            0x60 => 12,
            0x40 => 10,
            _ => 8,
        }),
        _ => None,
    };
    parsed.or_else(|| bit_depth(mime, profile))
}

fn hevc(config: &[u8]) -> Option<u8> {
    if config.first() == Some(&1) {
        return Some(8 + (config.get(17)? & 7));
    }
    let mut bits = parameter_set(config, 33, true)?;
    bits.take(4)?;
    let layers = bits.take(3)? as usize;
    bits.skip(1 + 96)?;
    let flags = bits.take(layers * 2)?;
    if layers > 0 {
        bits.skip((8 - layers) * 2)?;
    }
    for i in 0..layers {
        if flags & (2 << (i * 2)) != 0 {
            bits.skip(88)?;
        }
        if flags & (1 << (i * 2)) != 0 {
            bits.skip(8)?;
        }
    }
    bits.ue()?;
    bits.chroma()?;
    bits.ue()?;
    bits.ue()?;
    if bits.take(1)? != 0 {
        for _ in 0..4 {
            bits.ue()?;
        }
    }
    bits.depth()
}

fn avc(config: &[u8]) -> Option<u8> {
    let mut bits = parameter_set(config, 7, false)?;
    let profile = bits.take(8)?;
    if matches!(profile, 66 | 77 | 88) {
        return Some(8);
    }
    bits.skip(16)?;
    bits.ue()?;
    bits.chroma()?;
    bits.depth()
}

fn parameter_set(config: &[u8], kind: u8, hevc: bool) -> Option<Bits> {
    let offset = config.windows(4).position(|w| {
        w[..3] == [0, 0, 1] && (if hevc { (w[3] >> 1) & 63 } else { w[3] & 31 }) == kind
    })?;
    let data = config.get(offset + if hevc { 5 } else { 4 }..)?;
    let mut bytes = Vec::new();
    for (i, &value) in data.iter().enumerate() {
        if value != 3 || i < 2 || data[i - 2..i] != [0, 0] {
            bytes.push(value);
        }
    }
    Some(Bits { bytes, position: 0 })
}

struct Bits {
    bytes: Vec<u8>,
    position: usize,
}

impl Bits {
    fn skip(&mut self, count: usize) -> Option<()> {
        self.position += count;
        (self.position <= self.bytes.len() * 8).then_some(())
    }

    fn take(&mut self, count: usize) -> Option<u32> {
        let mut value = 0;
        for _ in 0..count {
            let byte = self.bytes.get(self.position / 8)?;
            value = value * 2 + u32::from((byte >> (7 - self.position % 8)) & 1);
            self.position += 1;
        }
        Some(value)
    }

    fn ue(&mut self) -> Option<u32> {
        let mut zeros = 0;
        while self.take(1)? == 0 {
            zeros += 1;
            if zeros > 30 {
                return None;
            }
        }
        Some((1 << zeros) - 1 + self.take(zeros)?)
    }

    fn chroma(&mut self) -> Option<()> {
        if self.ue()? == 3 {
            self.skip(1)?;
        }
        Some(())
    }

    fn depth(&mut self) -> Option<u8> {
        let value = self.ue()?;
        (value <= 8).then(|| 8 + value as u8)
    }
}
