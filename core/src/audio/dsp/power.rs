use super::sanitize::finite_or_zero;

pub fn mean_square(samples: &[f32]) -> f64 {
    let sum: f64 = samples
        .iter()
        .map(|&sample| f64::from(finite_or_zero(sample)).powi(2))
        .sum();
    sum / samples.len().max(1) as f64
}
