const STEREO: usize = 2;
const MINUS_3_DB: f32 = 0.70710677;

const FRONT_LEFT: usize = 0;
const FRONT_RIGHT: usize = 1;
const CENTRE: usize = 2;
const BACK_LEFT: usize = 4;
const BACK_RIGHT: usize = 5;
const SIDE_LEFT: usize = 6;
const SIDE_RIGHT: usize = 7;

pub struct Downmix {
    channels: usize,
    left: Vec<f32>,
    right: Vec<f32>,
}

type Weights = [(usize, f32)];

impl Downmix {
    pub fn for_channels(channels: usize) -> Result<Self, String> {
        match channels {
            0 => Err("A stream needs at least one channel, got 0".to_owned()),
            1 => Ok(build(1, &[(FRONT_LEFT, 1.0)], &[(FRONT_LEFT, 1.0)])),
            2 => Ok(build(2, &[(FRONT_LEFT, 1.0)], &[(FRONT_RIGHT, 1.0)])),
            6 => Ok(five_point_one()),
            8 => Ok(seven_point_one()),
            _ => Ok(parity_fallback(channels)),
        }
    }

    pub fn to_stereo(&self, samples: &[f32]) -> Vec<f32> {
        if self.channels == STEREO {
            return samples.to_vec();
        }
        samples
            .chunks_exact(self.channels)
            .flat_map(|frame| self.mix_frame(frame))
            .collect()
    }

    fn mix_frame(&self, frame: &[f32]) -> [f32; 2] {
        let mix = |weights: &[f32]| {
            frame
                .iter()
                .zip(weights)
                .fold(0.0_f32, |sum, (&sample, &weight)| sum + sample * weight)
        };
        [mix(&self.left), mix(&self.right)]
    }
}

fn five_point_one() -> Downmix {
    build(
        6,
        &[
            (FRONT_LEFT, 1.0),
            (CENTRE, MINUS_3_DB),
            (BACK_LEFT, MINUS_3_DB),
        ],
        &[
            (FRONT_RIGHT, 1.0),
            (CENTRE, MINUS_3_DB),
            (BACK_RIGHT, MINUS_3_DB),
        ],
    )
}

fn seven_point_one() -> Downmix {
    let side = MINUS_3_DB * MINUS_3_DB;
    build(
        8,
        &[
            (FRONT_LEFT, 1.0),
            (CENTRE, MINUS_3_DB),
            (BACK_LEFT, MINUS_3_DB),
            (SIDE_LEFT, side),
        ],
        &[
            (FRONT_RIGHT, 1.0),
            (CENTRE, MINUS_3_DB),
            (BACK_RIGHT, MINUS_3_DB),
            (SIDE_RIGHT, side),
        ],
    )
}

fn parity_fallback(channels: usize) -> Downmix {
    let left: Vec<(usize, f32)> = (0..channels).step_by(2).map(|slot| (slot, 0.0)).collect();
    let right: Vec<(usize, f32)> = (1..channels).step_by(2).map(|slot| (slot, 0.0)).collect();
    build(channels, &even_split(&left), &even_split(&right))
}

fn even_split(slots: &[(usize, f32)]) -> Vec<(usize, f32)> {
    let share = 1.0 / slots.len() as f32;
    slots.iter().map(|&(slot, _)| (slot, share)).collect()
}

fn build(channels: usize, left: &Weights, right: &Weights) -> Downmix {
    let scale = 1.0 / absolute_sum(left).max(absolute_sum(right)).max(1.0);
    Downmix {
        channels,
        left: weights(channels, left, scale),
        right: weights(channels, right, scale),
    }
}

fn absolute_sum(weights: &Weights) -> f32 {
    weights
        .iter()
        .fold(0.0_f32, |sum, &(_, weight)| sum + weight.abs())
}

fn weights(channels: usize, entries: &Weights, scale: f32) -> Vec<f32> {
    (0..channels)
        .map(|channel| {
            entries
                .iter()
                .find(|(slot, _)| *slot == channel)
                .map_or(0.0, |&(_, weight)| weight)
                * scale
        })
        .collect()
}
