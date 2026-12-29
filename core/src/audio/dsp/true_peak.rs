use std::f64::consts::PI;

const PHASES: usize = 4;
const TAPS: usize = 48;
const HALF_TAPS: usize = TAPS / 2;
pub const DETECTION_DELAY: usize = HALF_TAPS;

pub struct TruePeak {
    kernels: [[f64; TAPS]; PHASES],
    history: [[f64; TAPS]; 2],
}

impl TruePeak {
    pub fn new() -> Self {
        Self {
            kernels: std::array::from_fn(phase_kernel),
            history: [[0.0; TAPS]; 2],
        }
    }

    pub fn push(&mut self, frame: [f64; 2]) -> f64 {
        for (history, sample) in self.history.iter_mut().zip(frame) {
            history.copy_within(..TAPS - 1, 1);
            history[0] = sample;
        }
        self.peak()
    }

    fn peak(&self) -> f64 {
        let mut peak: f64 = 0.0;
        for history in &self.history {
            for kernel in &self.kernels {
                peak = peak.max(dot(kernel, history).abs());
            }
        }
        peak
    }
}

fn phase_kernel(phase: usize) -> [f64; TAPS] {
    let fraction = phase as f64 / PHASES as f64;
    let mut taps: [f64; TAPS] = std::array::from_fn(|k| {
        let distance = k as f64 - HALF_TAPS as f64 + fraction;
        sinc(distance) * blackman(distance)
    });
    let sum: f64 = taps.iter().sum();
    taps.iter_mut().for_each(|tap| *tap /= sum);
    taps
}

fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-12 {
        1.0
    } else {
        (PI * x).sin() / (PI * x)
    }
}

fn blackman(distance: f64) -> f64 {
    let half = HALF_TAPS as f64;
    if distance.abs() >= half {
        return 0.0;
    }
    let angle = PI * distance / half;
    0.42 + 0.5 * angle.cos() + 0.08 * (2.0 * angle).cos()
}

fn dot(kernel: &[f64; TAPS], history: &[f64; TAPS]) -> f64 {
    kernel.iter().zip(history).map(|(a, b)| a * b).sum()
}
