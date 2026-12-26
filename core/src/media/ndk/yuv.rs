use super::format::{Key, MediaFormat};
use crate::compositor::Frame;
use crate::export::route::{P010, PLANAR, SEMIPLANAR};

#[derive(Clone, Copy)]
pub struct Layout {
    width: usize,
    height: usize,
    stride: usize,
    rows: usize,
    left: usize,
    top: usize,
    rotation: i32,
    format: i32,
    matrix: Matrix,
}

impl Layout {
    pub fn read(media: &MediaFormat, rotation: i32, requested: i32) -> Result<Self, String> {
        let format = media.integer(c"color-format").unwrap_or(requested);
        if !matches!(format, P010 | PLANAR | SEMIPLANAR) || (requested == P010) != (format == P010)
        {
            return Err(format!(
                "Unsupported codec colour format {format:#x}, requested {requested:#x}"
            ));
        }
        let width = media.get_i32(Key::Width).ok_or("Missing frame width")?;
        let height = media.get_i32(Key::Height).ok_or("Missing frame height")?;
        let pitch = media.integer(c"stride").unwrap_or(0);
        let stride = if format == P010 && pitch / 2 >= width {
            pitch / 2
        } else {
            pitch.max(width)
        };
        let rows = media.integer(c"slice-height").unwrap_or(0).max(height);
        let [left, top, right, bottom] = media.crop(width, height);
        if left < 0
            || top < 0
            || right < left
            || bottom < top
            || right >= stride
            || bottom >= rows
            || stride > 16384
            || rows > 16384
            || stride % 2 != 0
            || rows % 2 != 0
        {
            return Err("Invalid YUV frame dimensions".into());
        }
        Ok(Self {
            width: (right - left + 1) as usize,
            height: (bottom - top + 1) as usize,
            stride: stride as usize,
            rows: rows as usize,
            left: left as usize,
            top: top as usize,
            rotation,
            format,
            matrix: Matrix::new(media, format),
        })
    }

    fn bytes(self) -> usize {
        self.stride * self.rows * 3 / 2 * self.unit()
    }

    fn unit(self) -> usize {
        if self.format == P010 { 2 } else { 1 }
    }

    fn chroma(self, x: usize, y: usize) -> (usize, usize) {
        let plane = self.stride * self.rows;
        let i = (y / 2) * (self.stride / 2) + x / 2;
        if self.format == PLANAR {
            (plane + i, plane + plane / 4 + i)
        } else {
            (plane + i * 2, plane + i * 2 + 1)
        }
    }

    pub fn oriented_size(self) -> (usize, usize) {
        if matches!(self.rotation, 90 | 270) {
            (self.height, self.width)
        } else {
            (self.width, self.height)
        }
    }

    pub fn decode(self, bytes: &[u8], size: Option<(usize, usize)>) -> Result<Frame, String> {
        if bytes.len() < self.bytes() {
            return Err(format!(
                "Short decoded frame ({} of {} bytes)",
                bytes.len(),
                self.bytes()
            ));
        }
        let (w, h) = self.oriented_size();
        let (width, height) = size.unwrap_or((w, h));
        Ok(Frame::from_fn(width, height, |x, y| {
            let (x, y) = (x * w / width, y * h / height);
            let (x, y) = match self.rotation {
                90 => (y, self.height - 1 - x),
                180 => (self.width - 1 - x, self.height - 1 - y),
                270 => (self.width - 1 - y, x),
                _ => (x, y),
            };
            self.pixel(bytes, x + self.left, y + self.top)
        }))
    }

    fn pixel(self, bytes: &[u8], x: usize, y: usize) -> [f32; 4] {
        let read = |i: usize| {
            if self.format == P010 {
                (u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]) >> 6) as f32
            } else {
                f32::from(bytes[i])
            }
        };
        let (u, v) = self.chroma(x, y);
        self.matrix.rgb(read(y * self.stride + x), read(u), read(v))
    }

    pub fn encode(self, frame: &Frame, data: &mut [u8], convert: bool) -> Result<usize, String> {
        if self.width % 2 != 0
            || self.height % 2 != 0
            || self.left != 0
            || self.top != 0
            || data.len() < self.bytes()
            || (frame.width(), frame.height()) != (self.width, self.height)
        {
            return Err("Encoder input dimensions do not match the rendered picture".into());
        }
        for y in (0..self.height).step_by(2) {
            for x in (0..self.width).step_by(2) {
                self.block(frame, data, x, y, convert);
            }
        }
        Ok(self.bytes())
    }

    fn block(self, frame: &Frame, data: &mut [u8], x: usize, y: usize, convert: bool) {
        let mut sum = [0.0; 2];
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let [r, g, b, _] = frame.pixel(x + dx, y + dy);
            let rgb = if convert {
                sdr_to_pq([r, g, b])
            } else {
                [r, g, b]
            };
            let [luma, u, v] = self.matrix.yuv(rgb);
            self.put(data, (y + dy) * self.stride + x + dx, luma);
            sum[0] += u;
            sum[1] += v;
        }
        let (u, v) = self.chroma(x, y);
        self.put(data, u, sum[0] * 0.25);
        self.put(data, v, sum[1] * 0.25);
    }

    fn put(self, bytes: &mut [u8], index: usize, value: f32) {
        if self.format == P010 {
            let word = (value.round().clamp(0.0, 1023.0) as u16) << 6;
            bytes[index * 2..index * 2 + 2].copy_from_slice(&word.to_le_bytes());
        } else {
            bytes[index] = value.round() as u8;
        }
    }
}

#[derive(Clone, Copy)]
struct Matrix {
    red: f32,
    blue: f32,
    black: f32,
    white: f32,
    center: f32,
    chroma: f32,
}

impl Matrix {
    fn new(media: &MediaFormat, format: i32) -> Self {
        let (red, blue) = match media.get_i32(Key::ColorStandard) {
            Some(6) => (0.2627, 0.0593),
            Some(2 | 4) => (0.299, 0.114),
            _ => (0.2126, 0.0722),
        };
        let full = media.get_i32(Key::ColorRange) == Some(1);
        let scale = if format == P010 { 4.0 } else { 1.0 };
        let peak = scale * 256.0 - 1.0;
        Self {
            red,
            blue,
            black: if full { 0.0 } else { 16.0 * scale },
            white: if full { peak } else { 219.0 * scale },
            center: 128.0 * scale,
            chroma: if full { peak } else { 224.0 * scale },
        }
    }

    fn rgb(self, y: f32, u: f32, v: f32) -> [f32; 4] {
        let l = (y - self.black) / self.white;
        let r = l + (v - self.center) * 2.0 * (1.0 - self.red) / self.chroma;
        let b = l + (u - self.center) * 2.0 * (1.0 - self.blue) / self.chroma;
        let g = (l - self.red * r - self.blue * b) / (1.0 - self.red - self.blue);
        [r, g, b, 1.0]
    }

    fn yuv(self, [r, g, b]: [f32; 3]) -> [f32; 3] {
        let l = self.red * r + (1.0 - self.red - self.blue) * g + self.blue * b;
        [
            self.black + l * self.white,
            self.center + (b - l) * self.chroma / (2.0 - 2.0 * self.blue),
            self.center + (r - l) * self.chroma / (2.0 - 2.0 * self.red),
        ]
    }
}

fn sdr_to_pq(sdr: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = sdr.map(|v| v.clamp(0.0, 1.0).powf(2.4));
    let bt2020 = [
        0.627404 * r + 0.329283 * g + 0.043313 * b,
        0.069097 * r + 0.91954 * g + 0.011363 * b,
        0.016391 * r + 0.088013 * g + 0.895596 * b,
    ];
    bt2020.map(|v| {
        let l = (v * 0.01).powf(2610.0 / 16384.0);
        ((3424.0 / 4096.0 + 2413.0 / 128.0 * l) / (1.0 + 2392.0 / 128.0 * l)).powf(2523.0 / 32.0)
    })
}
