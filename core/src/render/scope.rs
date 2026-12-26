use crate::compositor::Frame;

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

    fn record(&mut self, column: usize, sample: Sample) {
        let Sample { luma, cb, cr, rgb } = sample;
        self.histogram[luma] += 1;
        self.waveform[column * BINS + luma] += 1;
        self.vectorscope[cb * BINS + cr] += 1;
        for (channel, value) in rgb.into_iter().enumerate() {
            self.parade[(channel * BINS + column) * BINS + value] += 1;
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
        Sample::sdr([red, green, blue])
    }))
}

pub fn analyze_argb(width: usize, height: usize, argb: &[i32]) -> Option<Scopes> {
    let expected = width.saturating_mul(height);
    if width == 0 || height == 0 || argb.len() != expected {
        return None;
    }
    Some(analyze_samples(width, height, |index| {
        Sample::sdr(argb_channels(argb[index]))
    }))
}

pub fn analyze_bt2020_signal(frame: &Frame) -> Scopes {
    let width = frame.width();
    analyze_samples(width, frame.height(), |index| {
        let [red, green, blue, _] = frame.pixel(index % width, index / width);
        Sample::bt2020([red, green, blue])
    })
}

struct Sample {
    luma: usize,
    cb: usize,
    cr: usize,
    rgb: [usize; 3],
}

impl Sample {
    fn sdr([red, green, blue]: [u8; 3]) -> Self {
        let (cb, cr) = chroma_bins(red, green, blue);
        Self {
            luma: luma_bin(red, green, blue),
            cb,
            cr,
            rgb: [red, green, blue].map(usize::from),
        }
    }

    fn bt2020([red, green, blue]: [f32; 3]) -> Self {
        let luma = 0.2627 * red + 0.6780 * green + 0.0593 * blue;
        let cb = (blue - luma) / 1.8814;
        let cr = (red - luma) / 1.4746;
        Self {
            luma: signal_bin(luma),
            cb: signal_bin(cb + 0.5),
            cr: signal_bin(cr + 0.5),
            rgb: [red, green, blue].map(signal_bin),
        }
    }
}

fn signal_bin(value: f32) -> usize {
    (value.clamp(0.0, 1.0) * (BINS - 1) as f32).round() as usize
}

fn analyze_samples(width: usize, height: usize, sample_at: impl Fn(usize) -> Sample) -> Scopes {
    let stride_x = (width / BINS).max(1);
    let stride_y = (height / BINS).max(1);
    let mut scopes = Scopes::empty();
    for y in (0..height).step_by(stride_y) {
        for x in (0..width).step_by(stride_x) {
            scopes.record(x * BINS / width, sample_at(y * width + x));
        }
    }
    scopes
}

fn argb_channels(pixel: i32) -> [u8; 3] {
    let pixel = pixel as u32;
    [(pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8]
}

fn luma_bin(red: u8, green: u8, blue: u8) -> usize {
    let [red, green, blue] = [red, green, blue].map(|channel| f32::from(channel) / 255.0);
    signal_bin(0.2126 * red + 0.7152 * green + 0.0722 * blue)
}

fn chroma_bins(red: u8, green: u8, blue: u8) -> (usize, usize) {
    let [red, green, blue] = [red, green, blue].map(|channel| f32::from(channel) / 255.0);
    let luma = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
    let cb = (blue - luma) / 1.8556;
    let cr = (red - luma) / 1.5748;
    (signal_bin(cb + 0.5), signal_bin(cr + 0.5))
}
