use std::f64::consts::PI;
use std::sync::LazyLock;

pub const N_MELS: usize = 80;
pub const HOP: usize = 160;
const N_FFT: usize = 400;
const BINS: usize = N_FFT / 2 + 1;
const SAMPLE_RATE: f64 = 16_000.0;
const MAX_HZ: f64 = 8_000.0;
const MIN_POWER: f32 = 1e-10;
const DYNAMIC_RANGE: f32 = 8.0;
const LINEAR_HZ_PER_MEL: f64 = 200.0 / 3.0;
const LOG_START_HZ: f64 = 1_000.0;
const LOG_START_MEL: f64 = LOG_START_HZ / LINEAR_HZ_PER_MEL;

struct Tables {
    window: Vec<f32>,
    cosines: Vec<f32>,
    sines: Vec<f32>,
    filters: Vec<f32>,
    centers_hz: Vec<f64>,
}

static TABLES: LazyLock<Tables> = LazyLock::new(Tables::build);

impl Tables {
    fn build() -> Self {
        let edges = mel_edges_hz();
        let (cosines, sines) = dft_tables();
        Self {
            window: hann_window(),
            cosines,
            sines,
            filters: filter_bank(&edges),
            centers_hz: edges.get(1..=N_MELS).unwrap_or_default().to_vec(),
        }
    }
}

pub fn bin_center_hz(bin: usize) -> Option<f64> {
    TABLES.centers_hz.get(bin).copied()
}

pub fn log_mel(samples: &[f32]) -> Vec<f32> {
    let tables = &*TABLES;
    let frames = samples.len() / HOP;
    let mut mel = vec![0.0_f32; N_MELS * frames];
    let mut frame = vec![0.0_f32; N_FFT];
    let mut powers = vec![0.0_f32; BINS];
    for t in 0..frames {
        windowed_frame(samples, t * HOP, &tables.window, &mut frame);
        power_spectrum(&frame, tables, &mut powers);
        for (m, row) in tables.filters.as_chunks::<BINS>().0.iter().enumerate() {
            let energy: f32 = row.iter().zip(&powers).map(|(w, p)| w * p).sum();
            mel[m * frames + t] = energy.max(MIN_POWER).log10();
        }
    }
    normalise(&mut mel);
    mel
}

fn windowed_frame(samples: &[f32], center: usize, window: &[f32], frame: &mut [f32]) {
    for (n, (out, weight)) in frame.iter_mut().zip(window).enumerate() {
        let index = center as isize + n as isize - (N_FFT / 2) as isize;
        *out = reflected(samples, index) * weight;
    }
}

fn reflected(samples: &[f32], index: isize) -> f32 {
    let last = samples.len() as isize - 1;
    let mut position = index;
    if position < 0 {
        position = -position;
    }
    if position > last {
        position = 2 * last - position;
    }
    samples[position.clamp(0, last) as usize]
}

fn power_spectrum(frame: &[f32], tables: &Tables, powers: &mut [f32]) {
    let rows = tables
        .cosines
        .as_chunks::<N_FFT>()
        .0
        .iter()
        .zip(tables.sines.as_chunks::<N_FFT>().0.iter());
    for (power, (cos_row, sin_row)) in powers.iter_mut().zip(rows) {
        let re: f32 = frame.iter().zip(cos_row).map(|(x, c)| x * c).sum();
        let im: f32 = frame.iter().zip(sin_row).map(|(x, s)| x * s).sum();
        *power = re * re + im * im;
    }
}

fn normalise(mel: &mut [f32]) {
    let peak = mel.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let floor = peak - DYNAMIC_RANGE;
    for value in mel.iter_mut() {
        *value = (value.max(floor) + 4.0) / 4.0;
    }
}

fn hann_window() -> Vec<f32> {
    (0..N_FFT)
        .map(|n| (0.5 - 0.5 * (2.0 * PI * n as f64 / N_FFT as f64).cos()) as f32)
        .collect()
}

fn dft_tables() -> (Vec<f32>, Vec<f32>) {
    let mut cosines = Vec::with_capacity(BINS * N_FFT);
    let mut sines = Vec::with_capacity(BINS * N_FFT);
    for k in 0..BINS {
        for n in 0..N_FFT {
            let angle = 2.0 * PI * ((k * n) % N_FFT) as f64 / N_FFT as f64;
            cosines.push(angle.cos() as f32);
            sines.push(angle.sin() as f32);
        }
    }
    (cosines, sines)
}

fn mel_edges_hz() -> Vec<f64> {
    let top = hz_to_mel(MAX_HZ);
    (0..=N_MELS + 1)
        .map(|index| mel_to_hz(top * index as f64 / (N_MELS + 1) as f64))
        .collect()
}

fn filter_bank(edges: &[f64]) -> Vec<f32> {
    let mut filters = Vec::with_capacity(N_MELS * BINS);
    for edge in edges.windows(3).take(N_MELS) {
        let &[lower, center, upper] = edge else {
            continue;
        };
        let scale = 2.0 / (upper - lower);
        for k in 0..BINS {
            let hz = k as f64 * SAMPLE_RATE / N_FFT as f64;
            let rising = (hz - lower) / (center - lower);
            let falling = (upper - hz) / (upper - center);
            filters.push((rising.min(falling).max(0.0) * scale) as f32);
        }
    }
    filters
}

fn log_step() -> f64 {
    6.4_f64.ln() / 27.0
}

fn hz_to_mel(hz: f64) -> f64 {
    if hz < LOG_START_HZ {
        hz / LINEAR_HZ_PER_MEL
    } else {
        LOG_START_MEL + (hz / LOG_START_HZ).ln() / log_step()
    }
}

fn mel_to_hz(mel: f64) -> f64 {
    if mel < LOG_START_MEL {
        mel * LINEAR_HZ_PER_MEL
    } else {
        LOG_START_HZ * (log_step() * (mel - LOG_START_MEL)).exp()
    }
}
