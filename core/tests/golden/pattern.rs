use framewell_core::compositor::Frame;

pub const SIZE: usize = 4;
const EVEN: [f32; 4] = [0.1, 0.7, 0.4, 1.0];
const ODD: [f32; 4] = [0.9, 0.3, 0.6, 1.0];

pub fn ramp() -> Frame {
    Frame::from_fn(SIZE, SIZE, |x, y| [unit(x), unit(y), 0.5, 1.0])
}

pub fn checker() -> Frame {
    Frame::from_fn(SIZE, SIZE, |x, y| if (x + y) % 2 == 0 { EVEN } else { ODD })
}

pub fn solid(rgba: [f32; 4]) -> Frame {
    Frame::from_fn(SIZE, SIZE, |_, _| rgba)
}

pub fn columns(colors: [[f32; 4]; SIZE]) -> Frame {
    Frame::from_fn(SIZE, SIZE, |x, _| colors[x])
}

fn unit(index: usize) -> f32 {
    index as f32 / (SIZE - 1) as f32
}
