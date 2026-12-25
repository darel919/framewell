pub const BINS: usize = 256;
const PLANE: usize = BINS * BINS;
const CHANNELS: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scopes {
    pub histogram: [u32; BINS],
    waveform: Vec<u32>,
    vectorscope: Vec<u32>,
    parade: Vec<u32>,
}

impl Scopes {
    fn empty() -> Self {
        Self {
            histogram: [0; BINS],
            waveform: vec![0; PLANE],
            vectorscope: vec![0; PLANE],
            parade: vec![0; CHANNELS * PLANE],
        }
    }

    pub fn waveform_at(&self, column: usize, luma: usize) -> u32 {
        self.waveform[column * BINS + luma]
    }

    pub fn vectorscope_at(&self, cb: usize, cr: usize) -> u32 {
        self.vectorscope[cb * BINS + cr]
    }

    pub fn parade_at(&self, channel: usize, column: usize, value: usize) -> u32 {
        self.parade[(channel * BINS + column) * BINS + value]
    }

    pub fn to_flat(&self) -> Vec<i32> {
        self.histogram
            .iter()
            .chain(&self.waveform)
            .chain(&self.vectorscope)
            .chain(&self.parade)
            .map(|&count| count as i32)
            .collect()
    }

    fn record(&mut self, column: usize, [red, green, blue]: [u8; 3]) {
        let luma = luma_bin(red, green, blue);
        let (cb, cr) = chroma_bins(red, green, blue);
        self.histogram[luma] += 1;
        self.waveform[column * BINS + luma] += 1;
        self.vectorscope[cb * BINS + cr] += 1;
        for (channel, value) in [red, green, blue].into_iter().enumerate() {
            self.parade[(channel * BINS + column) * BINS + usize::from(value)] += 1;
        }
    }
}

pub fn analyze_rgba(width: usize, height: usize, rgba: &[u8]) -> Option<Scopes> {
    let expected = width.saturating_mul(height).saturating_mul(4);
    if width == 0 || height == 0 || rgba.len() != expected {
        return None;
    }
    let pixels = rgba.as_chunks::<4>().0;
    Some(analyze_samples(width, height, |index| {
        let [red, green, blue, _] = pixels[index];
        [red, green, blue]
    }))
}

pub fn analyze_argb(width: usize, height: usize, argb: &[i32]) -> Option<Scopes> {
    let expected = width.saturating_mul(height);
    if width == 0 || height == 0 || argb.len() != expected {
        return None;
    }
    Some(analyze_samples(width, height, |index| {
        argb_channels(argb[index])
    }))
}

fn analyze_samples(width: usize, height: usize, channels_at: impl Fn(usize) -> [u8; 3]) -> Scopes {
    let stride_x = (width / BINS).max(1);
    let stride_y = (height / BINS).max(1);
    let mut scopes = Scopes::empty();
    for y in (0..height).step_by(stride_y) {
        for x in (0..width).step_by(stride_x) {
            scopes.record(x * BINS / width, channels_at(y * width + x));
        }
    }
    scopes
}

fn argb_channels(pixel: i32) -> [u8; 3] {
    let pixel = pixel as u32;
    [(pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8]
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
