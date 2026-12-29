use crate::model::Transform;

const MIN_SCALE: f32 = 1e-4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Canvas {
    pub input_aspect: f32,
    pub output_aspect: f32,
}

pub fn visible_quad(transform: &Transform, canvas: Canvas) -> [[f32; 2]; 4] {
    let [left, right, bottom, top] = crop_bounds(transform);
    [[left, bottom], [right, bottom], [right, top], [left, top]]
        .map(|uv| source_to_output(uv, transform, canvas))
}

pub fn source_to_output(uv: [f32; 2], transform: &Transform, canvas: Canvas) -> [f32; 2] {
    let extent = fit_extent(canvas);
    let local: [f32; 2] = std::array::from_fn(|axis| (uv[axis] - 0.5) * 2.0 * extent[axis]);
    let scaled = local.map(|value| value * scale(transform));
    let (sin, cos) = transform.rotation.to_radians().sin_cos();
    let turned = [
        cos * scaled[0] - sin * scaled[1],
        sin * scaled[0] + cos * scaled[1],
    ];
    [
        turned[0] + transform.x * canvas.output_aspect,
        turned[1] + transform.y,
    ]
}

pub fn output_to_source(
    point: [f32; 2],
    transform: &Transform,
    canvas: Canvas,
) -> Option<[f32; 2]> {
    let extent = fit_extent(canvas);
    let offset = [
        point[0] - transform.x * canvas.output_aspect,
        point[1] - transform.y,
    ];
    let (sin, cos) = transform.rotation.to_radians().sin_cos();
    let factor = scale(transform);
    let local = [
        (cos * offset[0] + sin * offset[1]) / factor,
        (-sin * offset[0] + cos * offset[1]) / factor,
    ];
    let uv: [f32; 2] = std::array::from_fn(|axis| local[axis] / (2.0 * extent[axis]) + 0.5);
    let [left, right, bottom, top] = crop_bounds(transform);
    let inside = (left..=right).contains(&uv[0]) && (bottom..=top).contains(&uv[1]);
    inside.then_some(uv)
}

fn crop_bounds(transform: &Transform) -> [f32; 4] {
    [
        transform.crop_left,
        1.0 - transform.crop_right,
        transform.crop_bottom,
        1.0 - transform.crop_top,
    ]
}

fn scale(transform: &Transform) -> f32 {
    transform.scale.max(MIN_SCALE)
}

fn fit_extent(canvas: Canvas) -> [f32; 2] {
    if canvas.input_aspect > canvas.output_aspect {
        [
            canvas.output_aspect,
            canvas.output_aspect / canvas.input_aspect,
        ]
    } else {
        [canvas.input_aspect, 1.0]
    }
}
