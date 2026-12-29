pub const WIDTH: i32 = 1920;
pub const HEIGHT: i32 = 1080;
pub const SIDE_PANEL: i32 = WIDTH / 8;
pub const PICTURE: i32 = WIDTH - 2 * SIDE_PANEL;

pub fn reference_x(pixel: i32, width: i32) -> i32 {
    pixel * WIDTH / width
}

pub fn reference_y(pixel: i32, height: i32) -> i32 {
    pixel * HEIGHT / height
}
