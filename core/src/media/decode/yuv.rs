//! YUV 4:2:0 to RGBA conversion. BT.709, limited range, which is what HD H.264 and HEVC carry.
//! Chroma is sampled nearest-neighbour. Output is straight RGBA in [0, 1].

use crate::render::blend::Rgba;
use std::fmt;

/// One plane: its bytes, the distance between rows and between pixels in a row.
#[derive(Debug, Clone, Copy)]
pub struct Plane<'a> {
    pub data: &'a [u8],
    pub row_stride: usize,
    pub pixel_stride: usize,
}

/// A 4:2:0 frame. Planar I420 has pixel stride 1 on chroma. NV12 and NV21 interleave the
/// chroma planes, so their pixel stride is 2.
#[derive(Debug, Clone, Copy)]
pub struct Yuv420<'a> {
    pub width: usize,
    pub height: usize,
    pub y: Plane<'a>,
    pub u: Plane<'a>,
    pub v: Plane<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum YuvError {
    OddSize {
        width: usize,
        height: usize,
    },
    ShortPlane {
        plane: &'static str,
        need: usize,
        have: usize,
    },
}

impl fmt::Display for YuvError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OddSize { width, height } => {
                write!(formatter, "4:2:0 needs even sizes, got {width}x{height}")
            }
            Self::ShortPlane { plane, need, have } => {
                write!(formatter, "{plane} plane needs {need} bytes, has {have}")
            }
        }
    }
}

impl std::error::Error for YuvError {}

fn plane_need(plane: &Plane<'_>, width: usize, height: usize) -> usize {
    if width == 0 || height == 0 {
        return 0;
    }
    (height - 1) * plane.row_stride + (width - 1) * plane.pixel_stride + 1
}

fn check(frame: &Yuv420<'_>) -> Result<(), YuvError> {
    if !frame.width.is_multiple_of(2) || !frame.height.is_multiple_of(2) {
        return Err(YuvError::OddSize {
            width: frame.width,
            height: frame.height,
        });
    }
    let (cw, ch) = (frame.width / 2, frame.height / 2);
    for (name, plane, w, h) in [
        ("y", &frame.y, frame.width, frame.height),
        ("u", &frame.u, cw, ch),
        ("v", &frame.v, cw, ch),
    ] {
        let need = plane_need(plane, w, h);
        if plane.data.len() < need {
            return Err(YuvError::ShortPlane {
                plane: name,
                need,
                have: plane.data.len(),
            });
        }
    }
    Ok(())
}

/// Converts a frame to row-major RGBA, `width * height` entries.
pub fn to_rgba(frame: &Yuv420<'_>) -> Result<Vec<Rgba>, YuvError> {
    check(frame)?;
    let mut out = Vec::with_capacity(frame.width * frame.height);
    for row in 0..frame.height {
        for col in 0..frame.width {
            let y = frame.y.data[row * frame.y.row_stride + col * frame.y.pixel_stride];
            let (cr, cc) = (row / 2, col / 2);
            let u = frame.u.data[cr * frame.u.row_stride + cc * frame.u.pixel_stride];
            let v = frame.v.data[cr * frame.v.row_stride + cc * frame.v.pixel_stride];
            out.push(convert(y, u, v));
        }
    }
    Ok(out)
}

fn convert(y: u8, u: u8, v: u8) -> Rgba {
    let y = (f32::from(y) - 16.0) / 219.0;
    let cb = (f32::from(u) - 128.0) / 224.0;
    let cr = (f32::from(v) - 128.0) / 224.0;
    let r = y + 1.5748 * cr;
    let g = y - 0.1873 * cb - 0.4681 * cr;
    let b = y + 1.8556 * cb;
    [r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0), 1.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limited_range_white_and_black() {
        assert_eq!(convert(16, 128, 128), [0.0, 0.0, 0.0, 1.0]);
        let white = convert(235, 128, 128);
        assert!(white.iter().take(3).all(|c| (c - 1.0).abs() < 1e-6));
    }

    #[test]
    fn grey_stays_neutral() {
        let [r, g, b, a] = convert(126, 128, 128);
        assert!((r - g).abs() < 1e-6 && (g - b).abs() < 1e-6);
        assert_eq!(a, 1.0);
    }

    #[test]
    fn red_and_blue_push_chroma_the_right_way() {
        let [r, g, b, _] = convert(63, 102, 240);
        assert!(r > g && r > b, "high Cr should be red: {r} {g} {b}");
        let [r, _, b, _] = convert(63, 240, 102);
        assert!(b > r, "high Cb should be blue: {r} {b}");
    }

    #[test]
    fn nv12_and_i420_agree() {
        let y = [16u8, 235, 126, 63];
        let i420_u = [128u8];
        let i420_v = [240u8];
        let planar = Yuv420 {
            width: 2,
            height: 2,
            y: Plane {
                data: &y,
                row_stride: 2,
                pixel_stride: 1,
            },
            u: Plane {
                data: &i420_u,
                row_stride: 1,
                pixel_stride: 1,
            },
            v: Plane {
                data: &i420_v,
                row_stride: 1,
                pixel_stride: 1,
            },
        };
        let uv = [128u8, 240u8];
        let semi = Yuv420 {
            width: 2,
            height: 2,
            y: Plane {
                data: &y,
                row_stride: 2,
                pixel_stride: 1,
            },
            u: Plane {
                data: &uv,
                row_stride: 2,
                pixel_stride: 2,
            },
            v: Plane {
                data: &uv[1..],
                row_stride: 2,
                pixel_stride: 2,
            },
        };
        assert_eq!(to_rgba(&planar).unwrap(), to_rgba(&semi).unwrap());
    }

    #[test]
    fn padded_rows_are_skipped() {
        // Rows are 4 bytes apart but the picture is 2 pixels wide.
        let y = [16u8, 235, 0, 0, 16, 235, 0, 0];
        let u = [128u8, 0, 0, 0];
        let v = [128u8, 0, 0, 0];
        let frame = Yuv420 {
            width: 2,
            height: 2,
            y: Plane {
                data: &y,
                row_stride: 4,
                pixel_stride: 1,
            },
            u: Plane {
                data: &u,
                row_stride: 2,
                pixel_stride: 1,
            },
            v: Plane {
                data: &v,
                row_stride: 2,
                pixel_stride: 1,
            },
        };
        let out = to_rgba(&frame).unwrap();
        assert_eq!(out.len(), 4);
        assert_eq!(out[0], convert(16, 128, 128));
        assert_eq!(out[1], convert(235, 128, 128));
    }

    #[test]
    fn rejects_odd_sizes_and_short_planes() {
        let small = [0u8; 1];
        let odd = Yuv420 {
            width: 3,
            height: 2,
            y: Plane {
                data: &small,
                row_stride: 3,
                pixel_stride: 1,
            },
            u: Plane {
                data: &small,
                row_stride: 1,
                pixel_stride: 1,
            },
            v: Plane {
                data: &small,
                row_stride: 1,
                pixel_stride: 1,
            },
        };
        assert!(matches!(to_rgba(&odd), Err(YuvError::OddSize { .. })));
        let short = Yuv420 {
            width: 2,
            height: 2,
            y: Plane {
                data: &small,
                row_stride: 2,
                pixel_stride: 1,
            },
            u: Plane {
                data: &small,
                row_stride: 1,
                pixel_stride: 1,
            },
            v: Plane {
                data: &small,
                row_stride: 1,
                pixel_stride: 1,
            },
        };
        assert!(matches!(
            to_rgba(&short),
            Err(YuvError::ShortPlane { plane: "y", .. })
        ));
    }
}
