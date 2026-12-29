const MAX_BITS: usize = 15;
const END_OF_BLOCK: u16 = 256;
const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DISTANCE_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DISTANCE_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
const CODE_LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

pub fn zlib(stream: &[u8], limit: usize) -> Option<Vec<u8>> {
    let (&method, &flags) = (stream.first()?, stream.get(1)?);
    let header_valid = method & 0x0F == 8 && u16::from_be_bytes([method, flags]) % 31 == 0;
    if !header_valid || flags & 0x20 != 0 {
        return None;
    }
    let mut bits = Bits {
        data: stream,
        at: 16,
    };
    let mut out = Vec::new();
    while !block(&mut bits, &mut out, limit)? {}
    let checksum_at = bits.at.div_ceil(8);
    let stored = stream.get(checksum_at..checksum_at.checked_add(4)?)?;
    (u32::from_be_bytes(stored.try_into().ok()?) == adler32(&out)).then_some(out)
}

fn adler32(data: &[u8]) -> u32 {
    let (a, b) = data.iter().fold((1_u32, 0_u32), |(a, b), &byte| {
        let a = (a + u32::from(byte)) % 65521;
        (a, (b + a) % 65521)
    });
    (b << 16) | a
}

struct Bits<'a> {
    data: &'a [u8],
    at: usize,
}

impl Bits<'_> {
    fn take(&mut self, count: u8) -> Option<u16> {
        (0..count).try_fold(0_u16, |value, shift| {
            let byte = *self.data.get(self.at / 8)?;
            let bit = u16::from((byte >> (self.at % 8)) & 1);
            self.at += 1;
            Some(value | (bit << shift))
        })
    }
}

struct Huffman {
    counts: [u16; MAX_BITS + 1],
    symbols: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Option<Self> {
        let mut counts = [0_u16; MAX_BITS + 1];
        for &length in lengths {
            *counts.get_mut(usize::from(length))? += 1;
        }
        counts[0] = 0;
        let mut spare = 1_i32;
        for &count in counts.iter().skip(1) {
            spare = spare * 2 - i32::from(count);
            if spare < 0 {
                return None;
            }
        }
        let mut symbols = Vec::new();
        for wanted in 1..=MAX_BITS {
            let matching = lengths.iter().enumerate();
            symbols.extend(
                matching
                    .filter(|&(_, &length)| usize::from(length) == wanted)
                    .map(|(symbol, _)| symbol as u16),
            );
        }
        Some(Self { counts, symbols })
    }

    fn decode(&self, bits: &mut Bits<'_>) -> Option<u16> {
        let (mut code, mut first, mut index) = (0_i32, 0_i32, 0_i32);
        for &count in self.counts.iter().skip(1) {
            code |= i32::from(bits.take(1)?);
            let count = i32::from(count);
            if code - first < count {
                let at = usize::try_from(index + code - first).ok()?;
                return self.symbols.get(at).copied();
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

fn block(bits: &mut Bits<'_>, out: &mut Vec<u8>, limit: usize) -> Option<bool> {
    let last = bits.take(1)? == 1;
    match bits.take(2)? {
        0 => stored(bits, out, limit)?,
        1 => {
            let (literals, distances) = fixed_tables()?;
            compressed(bits, out, limit, &literals, &distances)?;
        }
        2 => {
            let (literals, distances) = dynamic_tables(bits)?;
            compressed(bits, out, limit, &literals, &distances)?;
        }
        _ => return None,
    }
    Some(last)
}

fn stored(bits: &mut Bits<'_>, out: &mut Vec<u8>, limit: usize) -> Option<()> {
    let start = bits.at.div_ceil(8);
    let header = bits.data.get(start..start.checked_add(4)?)?;
    let length = u16::from_le_bytes([*header.first()?, *header.get(1)?]);
    let inverse = u16::from_le_bytes([*header.get(2)?, *header.get(3)?]);
    if length != !inverse {
        return None;
    }
    let end = (start + 4).checked_add(usize::from(length))?;
    let data = bits.data.get(start + 4..end)?;
    if out.len().checked_add(data.len())? > limit {
        return None;
    }
    out.extend_from_slice(data);
    bits.at = end.checked_mul(8)?;
    Some(())
}

fn fixed_tables() -> Option<(Huffman, Huffman)> {
    let mut lengths = [8_u8; 288];
    lengths[144..256].fill(9);
    lengths[256..280].fill(7);
    Some((Huffman::new(&lengths)?, Huffman::new(&[5_u8; 30])?))
}

fn dynamic_tables(bits: &mut Bits<'_>) -> Option<(Huffman, Huffman)> {
    let literal_count = usize::from(bits.take(5)?) + 257;
    let distance_count = usize::from(bits.take(5)?) + 1;
    let code_count = usize::from(bits.take(4)?) + 4;
    let mut code_lengths = [0_u8; 19];
    for &slot in CODE_LENGTH_ORDER.iter().take(code_count) {
        *code_lengths.get_mut(slot)? = bits.take(3)? as u8;
    }
    let codes = Huffman::new(&code_lengths)?;
    let lengths = read_lengths(bits, &codes, literal_count + distance_count)?;
    let (literals, distances) = lengths.split_at_checked(literal_count)?;
    Some((Huffman::new(literals)?, Huffman::new(distances)?))
}

fn read_lengths(bits: &mut Bits<'_>, codes: &Huffman, total: usize) -> Option<Vec<u8>> {
    let mut lengths: Vec<u8> = Vec::with_capacity(total);
    while lengths.len() < total {
        let (value, repeat) = match codes.decode(bits)? {
            symbol @ 0..=15 => (symbol as u8, 1),
            16 => (*lengths.last()?, bits.take(2)? + 3),
            17 => (0, bits.take(3)? + 3),
            18 => (0, bits.take(7)? + 11),
            _ => return None,
        };
        lengths.extend(std::iter::repeat_n(value, usize::from(repeat)));
    }
    (lengths.len() == total).then_some(lengths)
}

fn compressed(
    bits: &mut Bits<'_>,
    out: &mut Vec<u8>,
    limit: usize,
    literals: &Huffman,
    distances: &Huffman,
) -> Option<()> {
    loop {
        let symbol = literals.decode(bits)?;
        if symbol == END_OF_BLOCK {
            return Some(());
        }
        if let Ok(literal) = u8::try_from(symbol) {
            out.push(literal);
        } else {
            copy_match(bits, out, usize::from(symbol) - 257, distances)?;
        }
        if out.len() > limit {
            return None;
        }
    }
}

fn copy_match(
    bits: &mut Bits<'_>,
    out: &mut Vec<u8>,
    index: usize,
    distances: &Huffman,
) -> Option<()> {
    let extra = bits.take(*LENGTH_EXTRA.get(index)?)?;
    let length = usize::from(*LENGTH_BASE.get(index)? + extra);
    let code = usize::from(distances.decode(bits)?);
    let extra = bits.take(*DISTANCE_EXTRA.get(code)?)?;
    let distance = usize::from(*DISTANCE_BASE.get(code)?) + usize::from(extra);
    let start = out.len().checked_sub(distance)?;
    for at in start..start + length {
        let byte = *out.get(at)?;
        out.push(byte);
    }
    Some(())
}
