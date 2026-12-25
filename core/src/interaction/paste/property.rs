use crate::model::Transform;

pub fn read(transform: &Transform, key: &str) -> Option<f32> {
    let mut copy = transform.clone();
    slot(&mut copy, key).map(|value| *value)
}

pub fn write(transform: &mut Transform, key: &str, value: f32) {
    if let Some(field) = slot(transform, key) {
        *field = value;
    }
}

fn slot<'a>(transform: &'a mut Transform, key: &str) -> Option<&'a mut f32> {
    Some(match key {
        "x" => &mut transform.x,
        "y" => &mut transform.y,
        "scale" => &mut transform.scale,
        "rotation" => &mut transform.rotation,
        "cropLeft" => &mut transform.crop_left,
        "cropTop" => &mut transform.crop_top,
        "cropRight" => &mut transform.crop_right,
        "cropBottom" => &mut transform.crop_bottom,
        "opacity" => &mut transform.opacity,
        _ => return None,
    })
}
