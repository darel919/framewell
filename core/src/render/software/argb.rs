use crate::compositor::Frame;

pub fn frame_from_argb(width: usize, height: usize, pixels: &[i32]) -> Option<Frame> {
    Frame::new(width, height, pixels.iter().copied().map(unpack).collect())
}

pub fn argb_from_frame(frame: &Frame) -> Vec<i32> {
    (0..frame.height())
        .flat_map(|y| (0..frame.width()).map(move |x| pack(frame.pixel(x, y))))
        .collect()
}

fn unpack(pixel: i32) -> [f32; 4] {
    let channel = |shift: u32| ((pixel >> shift) & 0xff) as f32 / 255.0;
    [channel(16), channel(8), channel(0), channel(24)]
}

fn pack([red, green, blue, alpha]: [f32; 4]) -> i32 {
    let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;
    ((byte(alpha) << 24) | (byte(red) << 16) | (byte(green) << 8) | byte(blue)) as i32
}
