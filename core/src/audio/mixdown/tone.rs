use super::RATE;
use std::f64::consts::TAU;

pub const FREQUENCY_HZ: i64 = 1_000;
pub const PEAK_DBFS: f64 = -20.0;

const PERIOD_FRAMES: i64 = RATE / FREQUENCY_HZ;

pub struct Tone {
    next_frame: i64,
}

impl Tone {
    pub fn new(first_frame: i64) -> Self {
        Self {
            next_frame: first_frame,
        }
    }

    pub fn fill(&mut self, output: &mut [f32]) {
        for stereo in output.as_chunks_mut::<2>().0 {
            let value = sample(self.next_frame);
            stereo[0] = value;
            stereo[1] = value;
            self.next_frame += 1;
        }
    }
}

pub fn sample(frame: i64) -> f32 {
    let phase = frame.rem_euclid(PERIOD_FRAMES) as f64 / PERIOD_FRAMES as f64;
    (amplitude() * (TAU * phase).sin()) as f32
}

fn amplitude() -> f64 {
    10f64.powf(PEAK_DBFS / 20.0)
}
