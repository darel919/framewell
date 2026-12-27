const RELATIVE_TOLERANCE: f64 = 0.05;
const ABSOLUTE_TOLERANCE: f64 = 0.01;

pub fn outputs_agree(reference: &[f32], candidate: &[f32]) -> bool {
    if reference.is_empty() || reference.len() != candidate.len() {
        return false;
    }
    if !reference
        .iter()
        .chain(candidate)
        .all(|value| value.is_finite())
    {
        return false;
    }
    let mut difference = 0.0;
    let mut magnitude = 0.0;
    for (&expected, &actual) in reference.iter().zip(candidate) {
        difference += f64::from((expected - actual).abs());
        magnitude += f64::from(expected.abs());
    }
    let count = reference.len() as f64;
    difference / count <= ABSOLUTE_TOLERANCE + RELATIVE_TOLERANCE * (magnitude / count)
}

#[cfg(test)]
mod tests {
    use super::outputs_agree;

    #[test]
    fn close_outputs_agree_and_wrong_ones_do_not() {
        let reference = [1.0, -1.0, 0.5, 0.0];
        assert!(outputs_agree(&reference, &[1.02, -0.98, 0.5, 0.0]));
        assert!(!outputs_agree(&reference, &[0.0, 0.5, -1.0, 1.0]));
        assert!(!outputs_agree(&reference, &reference[..3]));
        assert!(!outputs_agree(&reference, &[f32::NAN, -1.0, 0.5, 0.0]));
    }
}
