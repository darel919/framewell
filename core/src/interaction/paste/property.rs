use crate::model::Transform;
use crate::render::effects::transform_field;

pub fn read(transform: &Transform, key: &str) -> Option<f32> {
    let mut copy = transform.clone();
    transform_field(&mut copy, key).map(|value| *value)
}

pub fn write(transform: &mut Transform, key: &str, value: f32) {
    if let Some(field) = transform_field(transform, key) {
        *field = value;
    }
}
