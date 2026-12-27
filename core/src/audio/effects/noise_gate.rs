use std::f64::consts::TAU;

#[derive(Default)]
struct Channel {
    low: f64,
    upper: f64,
    envelope: [f64; 3],
}

pub(super) struct NoiseGate {
    channels: [Channel; 2],
    low_coefficient: f64,
    upper_coefficient: f64,
    attack: f64,
    release: f64,
    strength: f64,
}

impl NoiseGate {
    pub fn new(strength: f32, sample_rate: f64) -> Self {
        let strength = if strength.is_finite() {
            strength.clamp(0.0, 1.0)
        } else {
            0.0
        };
        Self {
            channels: [Channel::default(), Channel::default()],
            low_coefficient: coefficient(250.0, sample_rate),
            upper_coefficient: coefficient(4_000.0, sample_rate),
            attack: 1.0 - (-1.0 / (sample_rate * 0.005)).exp(),
            release: 1.0 - (-1.0 / (sample_rate * 0.1)).exp(),
            strength: f64::from(strength),
        }
    }

    pub fn process(&mut self, samples: &mut [f32]) {
        if self.strength == 0.0 {
            return;
        }
        for frame in samples.as_chunks_mut::<2>().0 {
            for (sample, channel) in frame.iter_mut().zip(&mut self.channels) {
                let input = f64::from(*sample);
                channel.low += self.low_coefficient * (input - channel.low);
                channel.upper += self.upper_coefficient * (input - channel.upper);
                let bands = [
                    channel.low,
                    channel.upper - channel.low,
                    input - channel.upper,
                ];
                let mut output = 0.0;
                for (band, envelope) in bands.into_iter().zip(&mut channel.envelope) {
                    let level = band.abs();
                    let rate = if level > *envelope {
                        self.attack
                    } else {
                        self.release
                    };
                    *envelope += rate * (level - *envelope);
                    let gate = (*envelope / 0.02).clamp(0.0, 1.0);
                    output += band * (1.0 - self.strength * (1.0 - gate));
                }
                *sample = output as f32;
            }
        }
    }
}

fn coefficient(frequency: f64, sample_rate: f64) -> f64 {
    1.0 - (-TAU * frequency / sample_rate).exp()
}
