const KNEE: f32 = 0.9;

pub fn soft_limit(samples: &mut [f32]) {
    for sample in samples.iter_mut() {
        *sample = if sample.is_nan() { 0.0 } else { limit(*sample) };
    }
}

fn limit(sample: f32) -> f32 {
    let magnitude = sample.abs();
    if magnitude <= KNEE {
        return sample;
    }
    let overshoot = (magnitude - KNEE) / (1.0 - KNEE);
    (KNEE + (1.0 - KNEE) * overshoot.tanh()).copysign(sample)
}
