use super::{
    Decoder, Extractor, Key, MediaFormat, bt2020_hdr, source_depth, validate_interpretation,
};
use crate::color::hdr::Hdr;
use crate::export::image_png::{Depth, Signal};
use crate::export::image_sequence::{MAX_PIXELS, check_depth};
use crate::export::{matroska, mp4, route::P010};
use crate::model::ColourSignal;
use std::path::Path;

#[derive(Clone, Copy)]
pub(super) struct PictureSignal {
    standard: i32,
    transfer: i32,
    range: i32,
}

impl Decoder {
    pub(crate) fn open_image(
        file: (i32, i64, i64),
        track_index: usize,
        start: i64,
        hdr: Option<Hdr>,
        depth: Depth,
        signal: Signal,
        interpretation: ColourSignal,
    ) -> Result<Self, String> {
        validate_interpretation(interpretation)?;
        let (extractor, format, bits, input) =
            image_input(file, track_index, hdr, depth, signal, interpretation)?;
        let mut decoder = Self::configure(extractor, format, start, bits == 10, hdr)?;
        decoder.managed = true;
        decoder.image_signal = Some(input);
        decoder.input = interpretation;
        Ok(decoder)
    }

    pub(crate) fn verify_image_source(
        file: (i32, i64, i64),
        track_index: usize,
        hdr: Option<Hdr>,
        depth: Depth,
        signal: Signal,
        interpretation: ColourSignal,
        transfer_override: bool,
    ) -> Result<(), String> {
        let (_, format, bits, input) =
            image_input(file, track_index, hdr, depth, signal, interpretation)?;
        let mime = format
            .get_string(Key::Mime)
            .ok_or("Video MIME is unavailable.")?;
        confirm_container(file, &mime, bits, input, transfer_override)
    }
}

fn image_input(
    (fd, offset, length): (i32, i64, i64),
    track_index: usize,
    hdr: Option<Hdr>,
    depth: Depth,
    signal: Signal,
    interpretation: ColourSignal,
) -> Result<(Extractor, MediaFormat, u8, PictureSignal), String> {
    let extractor = Extractor::open(fd, offset, length)?;
    let format = extractor.select_video(track_index)?;
    let mime = format
        .get_string(Key::Mime)
        .ok_or("Video MIME is unavailable.")?;
    if matches!(format.get_i32(Key::Profile), Some(0x2000))
        || !format.config(c"hdr10-plus-info").is_empty()
    {
        return Err("Dynamic HDR metadata cannot be preserved in PNG.".into());
    }
    let bits = source_depth(&format, &mime).ok_or("Video source bit depth is unavailable.")?;
    check_depth(bits, depth)?;
    let input = PictureSignal::read(&format)?;
    let hdr_confirmed = bt2020_hdr(&format);
    if (interpretation.transfer.is_none() && hdr_confirmed != hdr)
        || hdr.is_some() && (bits != 10 || signal == Signal::Rec709)
    {
        return Err("Video HDR signal differs from the sequence input or delivery signal.".into());
    }
    if hdr.is_none()
        && interpretation.transfer.is_none()
        && (input.standard, input.transfer) != (1, 3)
    {
        return Err(
            "PNG export requires a confirmed BT.709 SDR or BT.2020 HDR video input.".into(),
        );
    }
    check_size(&format)?;
    if !matches!(
        format
            .get_i32(Key::Rotation)
            .unwrap_or_default()
            .rem_euclid(360),
        0 | 90 | 180 | 270
    ) {
        return Err("The video uses an unsupported rotation.".into());
    }
    Ok((extractor, format, bits, input))
}

fn confirm_container(
    (fd, offset, length): (i32, i64, i64),
    mime: &str,
    bits: u8,
    input: PictureSignal,
    transfer_override: bool,
) -> Result<(), String> {
    let start = u64::try_from(offset).map_err(|error| error.to_string())?;
    let length = u64::try_from(length).ok();
    let descriptor = format!("/proc/self/fd/{fd}");
    let path = Path::new(&descriptor);
    let track = mp4::probe(path, start, length, None, mime)
        .or_else(|| matroska::probe(path, start, length, None, mime))
        .ok_or("The original video track cannot be independently inspected.")?;
    if track.icc
        || track.headers.is_empty()
        || track
            .headers
            .iter()
            .any(|header| header.depth != bits || header.subsampling != 1)
    {
        return Err("PNG export requires confirmed 4:2:0 video without an ICC profile.".into());
    }
    let mut matrix_confirmed = false;
    for signal in track
        .container_colour
        .into_iter()
        .chain(track.headers.into_iter().map(|header| header.signal))
    {
        matrix_confirmed |= input.confirm(signal, transfer_override)?;
    }
    if !matrix_confirmed {
        return Err("The video YUV matrix is unavailable.".into());
    }
    Ok(())
}

fn check_size(format: &MediaFormat) -> Result<(), String> {
    let width = format.get_i32(Key::Width).unwrap_or_default();
    let height = format.get_i32(Key::Height).unwrap_or_default();
    if width <= 0 || height <= 0 || i64::from(width) * i64::from(height) > MAX_PIXELS as i64 {
        return Err(
            "The video decoder picture size exceeds the PNG export limit or is unavailable.".into(),
        );
    }
    Ok(())
}

impl PictureSignal {
    fn read(format: &MediaFormat) -> Result<Self, String> {
        Ok(Self {
            standard: format
                .get_i32(Key::ColorStandard)
                .filter(|value| *value > 0)
                .ok_or("Video colour standard is unavailable.")?,
            transfer: format
                .get_i32(Key::ColorTransfer)
                .filter(|value| *value > 0)
                .ok_or("Video transfer is unavailable.")?,
            range: format
                .get_i32(Key::ColorRange)
                .filter(|value| matches!(*value, 1 | 2))
                .ok_or("Video range is unavailable.")?,
        })
    }

    fn confirm(self, signal: ColourSignal, transfer_override: bool) -> Result<bool, String> {
        let (primaries, transfer, matrix) = match (self.standard, self.transfer) {
            (1, 3) => (1, 1, 1),
            (6, 6) => (9, 16, 9),
            (6, 7) => (9, 18, 9),
            _ => return Err("Unsupported video colour signal.".into()),
        };
        for (reported, expected, overridden) in [
            (signal.primaries, primaries, false),
            (signal.transfer, transfer, transfer_override),
            (signal.matrix, matrix, false),
        ] {
            if !overridden && reported.is_some_and(|reported| reported != 2 && reported != expected)
            {
                return Err(
                    "The container, codec and Android decoder disagree on the video colour signal."
                        .into(),
                );
            }
        }
        if signal
            .full_range
            .is_some_and(|reported| reported != (self.range == 1))
        {
            return Err("The video range differs between the encoded track and decoder.".into());
        }
        Ok(signal.matrix == Some(matrix))
    }

    pub(super) fn require_output(self, format: &MediaFormat, requested: i32) -> Result<(), String> {
        check_size(format)?;
        let actual = format
            .integer(c"color-format")
            .ok_or("Decoder pixel format is unavailable.")?;
        if (actual == P010) != (requested == P010) {
            return Err("The decoder did not preserve the video bit depth.".into());
        }
        for (key, expected) in [
            (Key::ColorStandard, self.standard),
            (Key::ColorTransfer, self.transfer),
            (Key::ColorRange, self.range),
        ] {
            if format.get_i32(key) != Some(expected) {
                return Err("The decoder did not confirm the original video colour signal.".into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::PictureSignal;
    use crate::model::ColourSignal;

    #[test]
    fn transfer_override_relaxes_transfer_conflicts_only() {
        let android = PictureSignal {
            standard: 6,
            transfer: 7,
            range: 2,
        };
        let pq = ColourSignal {
            primaries: Some(9),
            transfer: Some(16),
            matrix: Some(9),
            full_range: Some(false),
        };

        assert!(
            android
                .confirm(pq, true)
                .expect("explicit transfer override")
        );
        assert!(android.confirm(pq, false).is_err());
        assert!(
            android
                .confirm(
                    ColourSignal {
                        matrix: Some(1),
                        ..pq
                    },
                    true,
                )
                .is_err()
        );
    }
}
