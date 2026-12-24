pub fn smoothing_coefficient(time_ms: f64, step_ms: f64) -> f64 {
    if time_ms > 0.0 {
        (-step_ms / time_ms).exp()
    } else {
        0.0
    }
}
