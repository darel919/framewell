pub const BINS: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scopes {
    pub histogram: [u32; BINS],
    waveform: Vec<u32>,
    vectorscope: Vec<u32>,
}

impl Scopes {
    fn empty() -> Self {
        Self {
            histogram: [0; BINS],
            waveform: vec![0; BINS * BINS],
            vectorscope: vec![0; BINS * BINS],
        }
    }

    pub fn waveform_at(&self, column: usize, luma: usize) -> u32 {
        self.waveform[column * BINS + luma]
    }

    pub fn vectorscope_at(&self, cb: usize, cr: usize) -> u32 {
        self.vectorscope[cb * BINS + cr]
    }

    fn record(&mut self, column: usize, [red, green, blue]: [u8; 3]) {
        let luma = luma_bin(red, green, blue);
        let (cb, cr) = chroma_bins(red, green, blue);
        self.histogram[luma] += 1;
        self.waveform[column * BINS + luma] += 1;
        self.vectorscope[cb * BINS + cr] += 1;
    }
}

pub fn analyze_rgba(width: usize, height: usize, rgba: &[u8]) -> Option<Scopes> {
    let expected = width.saturating_mul(height).saturating_mul(4);
    if width == 0 || height == 0 || rgba.len() != expected {
        return None;
    }
    let mut scopes = Scopes::empty();
    for (index, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
        let column = (index % width) * BINS / width;
        scopes.record(column, [pixel[0], pixel[1], pixel[2]]);
    }
    Some(scopes)
}

fn luma_bin(red: u8, green: u8, blue: u8) -> usize {
    let [red, green, blue] = [red, green, blue].map(i32::from);
    ((77 * red + 150 * green + 29 * blue) >> 8) as usize
}

fn chroma_bins(red: u8, green: u8, blue: u8) -> (usize, usize) {
    let [red, green, blue] = [red, green, blue].map(i32::from);
    let cb = ((-43 * red - 85 * green + 128 * blue) >> 8) + 128;
    let cr = ((128 * red - 107 * green - 21 * blue) >> 8) + 128;
    (cb as usize, cr as usize)
}
