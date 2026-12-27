#[derive(Clone, Copy)]
pub struct Matrix {
    pub red: f32,
    pub blue: f32,
    pub black: f32,
    pub white: f32,
    pub center: f32,
    pub chroma: f32,
}

impl Matrix {
    pub fn new(standard: Option<i32>, range: Option<i32>, ten_bit: bool) -> Self {
        let (red, blue) = match standard {
            Some(6) => (0.2627, 0.0593),
            Some(2 | 4) => (0.299, 0.114),
            _ => (0.2126, 0.0722),
        };
        let full = range == Some(1);
        let scale = if ten_bit { 4.0 } else { 1.0 };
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

    pub fn interpreted(
        self,
        signal: crate::model::ColourSignal,
        ten_bit: bool,
    ) -> Result<Self, String> {
        let (red, blue) = match signal.matrix {
            None => (self.red, self.blue),
            Some(1) => (0.2126, 0.0722),
            Some(5 | 6) => (0.299, 0.114),
            Some(9) => (0.2627, 0.0593),
            Some(code) => return Err(format!("Unsupported decoded YCbCr matrix {code}")),
        };
        let mut matrix = signal.full_range.map_or(self, |full| {
            Self::new(None, Some(if full { 1 } else { 2 }), ten_bit)
        });
        matrix.red = red;
        matrix.blue = blue;
        Ok(matrix)
    }

    pub fn rgb(self, y: f32, u: f32, v: f32) -> [f32; 4] {
        let l = (y - self.black) / self.white;
        let r = l + (v - self.center) * 2.0 * (1.0 - self.red) / self.chroma;
        let b = l + (u - self.center) * 2.0 * (1.0 - self.blue) / self.chroma;
        let g = (l - self.red * r - self.blue * b) / (1.0 - self.red - self.blue);
        [r, g, b, 1.0]
    }

    #[cfg(target_os = "android")]
    pub fn yuv(self, [r, g, b]: [f32; 3]) -> [f32; 3] {
        let l = self.red * r + (1.0 - self.red - self.blue) * g + self.blue * b;
        [
            self.black + l * self.white,
            self.center + (b - l) * self.chroma / (2.0 - 2.0 * self.blue),
            self.center + (r - l) * self.chroma / (2.0 - 2.0 * self.red),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_range_p010_preserves_code_steps_and_headroom() {
        let matrix = Matrix::new(Some(6), Some(2), true);
        assert_eq!(matrix.rgb(64.0, 512.0, 512.0), [0.0, 0.0, 0.0, 1.0]);
        let [r, _, _, _] = matrix.rgb(65.0, 512.0, 512.0);
        assert!((r - 1.0 / 876.0).abs() < 1e-7);
        assert!(matrix.rgb(1023.0, 512.0, 512.0)[0] > 1.0);
    }
}

#[cfg(test)]
#[test]
fn a_saved_full_range_bt601_override_controls_yuv_decoding() {
    let matrix = Matrix::new(Some(6), Some(2), false)
        .interpreted(
            crate::model::ColourSignal {
                matrix: Some(6),
                full_range: Some(true),
                ..Default::default()
            },
            false,
        )
        .expect("BT.601 can reinterpret a YCbCr plane");
    assert_eq!(matrix.rgb(0.0, 128.0, 128.0), [0.0, 0.0, 0.0, 1.0]);
    let [r, _, b, _] = matrix.rgb(128.0, 128.0, 192.0);
    assert!((r - (128.0 + 1.402 * 64.0) / 255.0).abs() < 1e-6);
    assert!((b - 128.0 / 255.0).abs() < 1e-6);
}
