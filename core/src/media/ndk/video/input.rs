use super::{Decoder, Extractor, Key, bt2020_hdr, source_depth};
use crate::color::hdr::Hdr;
use crate::model::ColourSignal;

impl Decoder {
    pub fn open_interpreted(
        file: (i32, i64, i64),
        track_index: usize,
        start: i64,
        expected_hdr: Option<Hdr>,
        input: ColourSignal,
    ) -> Result<Self, String> {
        let extractor = Extractor::open(file.0, file.1, file.2)?;
        let format = extractor.select_video(track_index)?;
        validate_interpretation(input)?;
        let transfer = format.get_i32(Key::ColorTransfer);
        if input.transfer.is_none()
            && ((expected_hdr.is_some() && bt2020_hdr(&format) != expected_hdr)
                || (expected_hdr.is_none() && matches!(transfer, Some(6 | 7))))
        {
            return Err(
                "The video track does not confirm the HDR transfer needed for mastered decoding"
                    .into(),
            );
        }
        let mime = format.get_string(Key::Mime).ok_or("Missing video MIME")?;
        let depth = source_depth(&format, &mime);
        let ten_bit = expected_hdr.is_some() || depth.is_some_and(|depth| depth > 8);
        let mut decoder = Self::configure(extractor, format, start, ten_bit, expected_hdr)?;
        decoder.managed = true;
        decoder.input = input;
        Ok(decoder)
    }
}

pub(super) fn validate_interpretation(input: ColourSignal) -> Result<(), String> {
    if !matches!(
        (input.primaries, input.transfer),
        (Some(9) | None, Some(16 | 18)) | (Some(1) | None, Some(1 | 6 | 14 | 15)) | (_, None)
    ) {
        return Err(
            "The selected input primaries and transfer are unsupported on this decoder".into(),
        );
    }
    Ok(())
}
