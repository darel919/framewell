pub const FULL_CODE: i32 = 255;

const PERCENT_SCALE: i32 = 100;
const CHANNEL_MASK: u32 = 0x00FF_FFFF;
const OPAQUE: u32 = 0xFF00_0000;

pub fn percent_code(percent: i32) -> i32 {
    (FULL_CODE * percent + PERCENT_SCALE / 2) / PERCENT_SCALE
}

pub fn ramp(position: i32, start: i32, end: i32) -> i32 {
    if end - start <= 1 {
        return 0;
    }
    let last = end - start - 1;
    (FULL_CODE * (position - start) + last / 2) / last
}

pub fn gray(code: i32) -> u32 {
    pack(code, code, code)
}

pub fn gray_percent(percent: i32) -> u32 {
    gray(percent_code(percent))
}

pub fn scaled(code: i32, red: i32, green: i32, blue: i32) -> u32 {
    pack(red * code, green * code, blue * code)
}

pub fn opaque_rgb(argb: u32) -> u32 {
    OPAQUE | (argb & CHANNEL_MASK)
}

fn pack(red: i32, green: i32, blue: i32) -> u32 {
    OPAQUE | ((red as u32) << 16) | ((green as u32) << 8) | blue as u32
}
