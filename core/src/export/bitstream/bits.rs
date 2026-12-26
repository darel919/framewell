pub struct Bits<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Bits<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    pub fn skip(&mut self, count: usize) -> Option<()> {
        self.position = self.position.checked_add(count)?;
        (self.position.div_ceil(8) <= self.bytes.len()).then_some(())
    }

    pub fn take(&mut self, count: usize) -> Option<u32> {
        if count > 32 {
            return None;
        }
        let mut value = 0;
        for _ in 0..count {
            let byte = self.bytes.get(self.position / 8)?;
            value = (value << 1) | u32::from((byte >> (7 - self.position % 8)) & 1);
            self.position += 1;
        }
        Some(value)
    }

    pub fn flag(&mut self) -> Option<bool> {
        Some(self.take(1)? == 1)
    }

    pub fn ue(&mut self) -> Option<u32> {
        let mut zeros = 0;
        while !self.flag()? {
            zeros += 1;
            if zeros > 31 {
                return None;
            }
        }
        Some((1 << zeros) - 1 + self.take(zeros)?)
    }

    pub fn se(&mut self) -> Option<i64> {
        let code = self.ue()?;
        let magnitude = i64::from(code.div_ceil(2));
        Some(if code & 1 == 1 { magnitude } else { -magnitude })
    }

    pub fn many_ue(&mut self, count: u32) -> Option<()> {
        for _ in 0..count {
            self.ue()?;
        }
        Some(())
    }
}

pub fn rbsp(data: &[u8]) -> Vec<u8> {
    let mut zeros = 0;
    data.iter()
        .copied()
        .filter(|&byte| {
            if byte == 3 && zeros == 2 {
                zeros = 0;
                return false;
            }
            zeros = if byte == 0 { zeros + 1 } else { 0 };
            true
        })
        .collect()
}
