use crate::interpretation::normalize_ycbcr_codes;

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
        let [l, cb, cr] =
            normalize_ycbcr_codes([y, u, v], self.black, self.white, self.center, self.chroma);
        let r = l + cr * 2.0 * (1.0 - self.red);
        let b = l + cb * 2.0 * (1.0 - self.blue);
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
    use crate::color::reference::{self, SignalMatrix, SignalRange};
    use crate::compositor::Frame;
    use crate::model::{ColourStandard, ColourTags, ColourTransfer, Media, Project, Us};
    use crate::render::Lut3d;
    use crate::render::fault::{Intent, Session};
    use crate::render::scope::analyze_bt2020_signal;
    use crate::render::software::{FrameSource, render_delivery_observed};
    use serde_json::json;

    struct DecodedFrame(Frame);

    impl FrameSource for DecodedFrame {
        fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
            Ok(self.0.clone())
        }

        fn lut(&self, path: &str) -> Result<Lut3d, String> {
            Err(format!("no LUT source for {path}"))
        }
    }

    fn project(intent: &str, standard: &str, transfer: &str, size: (usize, usize)) -> Project {
        serde_json::from_value(json!({
            "activeSequenceId": "seq",
            "media": [{
                "id": "source", "uri": "source", "kind": "video",
                "colour": {"standard": standard, "transfer": transfer}
            }],
            "sequences": [{
                "id": "seq", "width": size.0, "height": size.1,
                "colourPolicy": {"intent": intent},
                "tracks": [{"id": "video", "kind": "video", "clips": [{
                    "id": "clip", "mediaId": "source", "startUs": 0,
                    "durationUs": 1000000, "sourceInUs": 0
                }]}]
            }]
        }))
        .expect("software import fixture")
    }

    fn deliver(frame: Frame, project: &Project, transfer: ColourTransfer) -> Frame {
        let size = (frame.width(), frame.height());
        let mut session = Session::new(Intent::Export);
        let delivered = render_delivery_observed(
            project,
            0,
            size,
            &DecodedFrame(frame),
            &mut session,
            transfer,
        )
        .expect("software delivery renders");
        assert!(session.ledger().substitutions().is_empty());
        delivered
    }

    fn encoded_codes(rgb: [f64; 3], range: SignalRange) -> [f32; 3] {
        let [y, cb, cr] = reference::encoded_ycbcr(rgb, SignalMatrix::Bt709);
        [
            reference::quantize_signal(y, 8, range).expect("8-bit luma"),
            reference::quantize_chroma(cb, 8, range).expect("8-bit Cb"),
            reference::quantize_chroma(cr, 8, range).expect("8-bit Cr"),
        ]
        .map(f32::from)
    }

    fn decoded_bars(matrix: Matrix, range: SignalRange) -> Frame {
        let bars = [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.5, 0.5, 0.5],
            [1.0, 1.0, 1.0],
            [0.0, 0.0, 0.0],
        ];
        let pixels = bars
            .into_iter()
            .map(|rgb| {
                let [y, cb, cr] = encoded_codes(rgb, range);
                matrix.rgb(y, cb, cr)
            })
            .collect();
        Frame::new(6, 1, pixels)
            .expect("six decoded bars")
            .with_colour(Some(ColourTags {
                standard: ColourStandard::Bt709,
                transfer: ColourTransfer::Sdr,
            }))
    }

    fn maximum_error(frame: &Frame, expected: &[[f64; 3]]) -> f64 {
        expected
            .iter()
            .enumerate()
            .flat_map(|(x, wanted)| {
                frame
                    .pixel(x, 0)
                    .into_iter()
                    .take(3)
                    .zip(wanted.iter().copied())
                    .map(|(actual, target)| (f64::from(actual) - target).abs())
            })
            .fold(0.0, f64::max)
    }

    #[test]
    fn full_and_limited_rec709_imports_reach_the_same_software_bars() {
        let expected = [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.5, 0.5, 0.5],
            [1.0, 1.0, 1.0],
            [0.0, 0.0, 0.0],
        ];
        let target = project("rec709", "BT709", "SDR", (expected.len(), 1));
        let full = deliver(
            decoded_bars(Matrix::new(Some(1), Some(1), false), SignalRange::Full),
            &target,
            ColourTransfer::Sdr,
        );
        let limited = deliver(
            decoded_bars(Matrix::new(Some(1), Some(2), false), SignalRange::Limited),
            &target,
            ColourTransfer::Sdr,
        );
        assert!(maximum_error(&full, &expected) <= 3.0 / 255.0);
        assert!(maximum_error(&limited, &expected) <= 3.0 / 255.0);
        for x in 0..expected.len() {
            let full_pixel = full.pixel(x, 0);
            let limited_pixel = limited.pixel(x, 0);
            for (channel, (full_value, limited_value)) in full_pixel
                .into_iter()
                .zip(limited_pixel)
                .take(3)
                .enumerate()
            {
                assert!(
                    (full_value - limited_value).abs() <= 3.0 / 255.0,
                    "bar {x} channel {channel} differs between full and limited import"
                );
            }
        }
    }

    #[test]
    fn software_delivery_rejects_bt601_and_full_range_decodes_of_bt709_limited_bars() {
        let expected = [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.5, 0.5, 0.5],
            [1.0, 1.0, 1.0],
            [0.0, 0.0, 0.0],
        ];
        let target = project("rec709", "BT709", "SDR", (expected.len(), 1));
        let bt601 = deliver(
            decoded_bars(Matrix::new(Some(2), Some(2), false), SignalRange::Limited),
            &target,
            ColourTransfer::Sdr,
        );
        let full_range = deliver(
            decoded_bars(Matrix::new(Some(1), Some(1), false), SignalRange::Limited),
            &target,
            ColourTransfer::Sdr,
        );
        assert!(maximum_error(&bt601, &expected) > 0.05);
        assert!(maximum_error(&full_range, &expected) > 0.05);
    }

    fn hdr_frame(transfer: ColourTransfer, signal: f64) -> (Frame, u16) {
        let code = reference::quantize_signal(signal, 10, SignalRange::Limited)
            .expect("10-bit limited luma");
        let matrix = Matrix::new(Some(6), Some(2), true);
        let pixel = matrix.rgb(f32::from(code), 512.0, 512.0);
        let standard = ColourStandard::Bt2020;
        (
            Frame::new(1, 1, vec![pixel])
                .expect("one HDR sample")
                .with_colour(Some(ColourTags { standard, transfer })),
            code,
        )
    }

    fn assert_signal(frame: &Frame, expected: f64, label: &str) {
        for channel in frame.pixel(0, 0).into_iter().take(3) {
            assert!(
                (f64::from(channel) - expected).abs() <= 1.0 / 1023.0,
                "{label} channel {channel} differs from {expected}"
            );
        }
    }

    fn assert_bt2020_scope(frame: &Frame, signal: f64) {
        let bin = (signal.clamp(0.0, 1.0) * 255.0).round() as usize;
        assert_eq!(analyze_bt2020_signal(frame).histogram[bin], 1);
    }

    fn neutral_ramp(codes: &[u16], bottleneck: bool) -> Frame {
        let matrix = Matrix::new(Some(6), Some(2), true);
        let pixels = codes.iter().map(|code| {
            let [red, green, blue, alpha] = matrix.rgb(f32::from(*code), 512.0, 512.0);
            let rgb = if bottleneck {
                [red, green, blue].map(|value| (value * 255.0).round() / 255.0)
            } else {
                [red, green, blue]
            };
            [rgb[0], rgb[1], rgb[2], alpha]
        });
        Frame::new(codes.len(), 1, pixels.collect())
            .expect("neutral ramp")
            .with_colour(Some(ColourTags {
                standard: ColourStandard::Bt2020,
                transfer: ColourTransfer::Pq,
            }))
    }

    fn pq_codes(frame: &Frame) -> Vec<u16> {
        (0..frame.width())
            .map(|x| (frame.pixel(x, 0)[0] * 1023.0).round() as u16)
            .collect()
    }

    fn repeated_codes(codes: impl IntoIterator<Item = u16>) -> Vec<[u16; 3]> {
        codes.into_iter().map(|code| [code; 3]).collect()
    }

    fn expected_pq_codes(codes: &[u16]) -> Vec<[u16; 3]> {
        repeated_codes(codes.iter().map(|code| {
            let signal = reference::decode_signal(*code, 10, SignalRange::Limited)
                .expect("valid limited-range code");
            let nits = reference::pq_eotf(signal);
            let mapped = if nits <= 1000.0 {
                nits
            } else {
                10_000.0 - 9_000.0 * (-(nits - 1000.0) / 9_000.0).exp()
            };
            reference::quantize_signal(reference::pq_oetf(mapped), 10, SignalRange::Full)
                .expect("valid full-range code")
        }))
    }

    #[test]
    fn pq_and_hlg_imports_round_trip_through_the_software_path_to_their_targets() {
        let pq_signal = reference::pq_oetf(203.0);
        let (pq, pq_code) = hdr_frame(ColourTransfer::Pq, pq_signal);
        let pq_project = project("pq", "BT2020", "PQ", (1, 1));
        let pq_out = deliver(pq, &pq_project, ColourTransfer::Pq);
        assert_signal(
            &pq_out,
            reference::decode_signal(pq_code, 10, SignalRange::Limited).expect("decoded PQ code"),
            "PQ",
        );
        assert_bt2020_scope(
            &pq_out,
            reference::decode_signal(pq_code, 10, SignalRange::Limited)
                .expect("decoded PQ scope code"),
        );

        let (hlg, hlg_code) = hdr_frame(ColourTransfer::Hlg, 0.75);
        let hlg_project = project("hlg", "BT2020", "HLG", (1, 1));
        let hlg_out = deliver(hlg, &hlg_project, ColourTransfer::Hlg);
        assert_signal(
            &hlg_out,
            reference::decode_signal(hlg_code, 10, SignalRange::Limited).expect("decoded HLG code"),
            "HLG",
        );
        assert_bt2020_scope(
            &hlg_out,
            reference::decode_signal(hlg_code, 10, SignalRange::Limited)
                .expect("decoded HLG scope code"),
        );
    }

    #[test]
    fn software_delivery_detects_an_hdr_transfer_flip() {
        let signal = reference::pq_oetf(203.0);
        let (pq, _) = hdr_frame(ColourTransfer::Pq, signal);
        let expected_project = project("pq", "BT2020", "PQ", (1, 1));
        let expected = deliver(pq.clone(), &expected_project, ColourTransfer::Pq);
        let wrong_transfer = pq.with_colour(Some(ColourTags {
            standard: ColourStandard::Bt2020,
            transfer: ColourTransfer::Hlg,
        }));
        let wrong = deliver(wrong_transfer, &expected_project, ColourTransfer::Pq);
        assert!((expected.pixel(0, 0)[0] - wrong.pixel(0, 0)[0]).abs() > 0.05);
    }

    #[test]
    fn software_pq_delivery_matches_the_limited_10_bit_neutral_ramp_reference() {
        let codes: Vec<u16> = (64..=940).collect();
        let expected = expected_pq_codes(&codes);
        let target = project("pq", "BT2020", "PQ", (codes.len(), 1));
        let delivered = deliver(neutral_ramp(&codes, false), &target, ColourTransfer::Pq);
        let output = pq_codes(&delivered);
        let sample = repeated_codes(output.iter().copied());
        assert!(crate::render::golden::identity::check(&expected, &sample, 10).is_ok());

        let bottleneck = deliver(neutral_ramp(&codes, true), &target, ColourTransfer::Pq);
        let fault = repeated_codes(pq_codes(&bottleneck));
        assert!(crate::render::golden::identity::check(&expected, &fault, 10).is_err());
    }

    #[test]
    fn video_range_p010_preserves_code_steps_and_headroom() {
        let matrix = Matrix::new(Some(6), Some(2), true);
        assert_eq!(matrix.rgb(64.0, 512.0, 512.0), [0.0, 0.0, 0.0, 1.0]);
        let [r, _, _, _] = matrix.rgb(65.0, 512.0, 512.0);
        assert!((r - 1.0 / 876.0).abs() < 1e-7);
        assert!(matrix.rgb(1023.0, 512.0, 512.0)[0] > 1.0);
    }

    #[test]
    fn native_decoder_matrix_uses_shared_full_and_limited_range_levels() {
        for (range, ten_bit, black, white, center, step) in [
            (1, false, 0.0, 255.0, 128.0, 1.0),
            (2, false, 16.0, 235.0, 128.0, 1.0),
            (1, true, 0.0, 1023.0, 512.0, 1.0),
            (2, true, 64.0, 940.0, 512.0, 1.0),
        ] {
            let matrix = Matrix::new(Some(1), Some(range), ten_bit);
            assert_eq!(matrix.rgb(black, center, center), [0.0, 0.0, 0.0, 1.0]);
            assert_eq!(matrix.rgb(white, center, center), [1.0, 1.0, 1.0, 1.0]);
            assert!(matrix.rgb(black - step, center, center)[0] < 0.0);
            assert!(matrix.rgb(white + step, center, center)[0] > 1.0);
        }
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
