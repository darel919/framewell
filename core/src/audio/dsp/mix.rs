pub fn dry_wet(dry: f32, wet: f64, mix: f64) -> f32 {
    (f64::from(dry) * (1.0 - mix) + wet * mix) as f32
}
