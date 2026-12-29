#[cfg(any(target_os = "android", test))]
use super::decoded::Decoded;
#[cfg(target_os = "android")]
use super::frame::Degraded;
use super::plan::{SourceNeed, needs, needs_with_proxies, preview_size};
#[cfg(target_os = "android")]
use crate::compositor::Domain;
#[cfg(any(target_os = "android", test))]
use crate::compositor::Frame;
#[cfg(target_os = "android")]
use crate::model::ColourTransfer;
#[cfg(any(target_os = "android", test))]
use crate::model::Sequence;
use crate::model::{Project, Us};
use crate::render::output::active_sequence;

pub fn preview_needs(project: &Project, time_us: Us) -> Result<Vec<SourceNeed>, String> {
    needs(project, time_us, preview_size(active_sequence(project)?))
}

pub fn preview_needs_with_proxies(
    project: &Project,
    time_us: Us,
    use_proxies: bool,
) -> Result<Vec<SourceNeed>, String> {
    needs_with_proxies(
        project,
        time_us,
        preview_size(active_sequence(project)?),
        use_proxies,
    )
}

#[cfg(any(target_os = "android", test))]
pub(crate) fn hdr_tail_offset(
    requested: bool,
    pixel_count: usize,
    output_size: usize,
    written: usize,
) -> Option<usize> {
    (requested && output_size > pixel_count && written == output_size).then_some(pixel_count)
}

#[cfg(target_os = "android")]
pub(crate) struct MasteredFrame {
    composite: Frame,
    domain: Domain,
    transfer: Option<ColourTransfer>,
    degraded: Degraded,
}

#[cfg(target_os = "android")]
impl MasteredFrame {
    pub(crate) fn size(&self) -> (usize, usize) {
        (self.composite.width(), self.composite.height())
    }

    pub(crate) fn degraded(&self) -> Degraded {
        self.degraded
    }

    pub(crate) fn write_into(
        &self,
        expected_size: (usize, usize),
        output: &mut [i32],
    ) -> Result<usize, String> {
        if self.size() != expected_size {
            return Err(format!(
                "softwarePreview.sizeMismatch: expected {}x{}, rendered {}x{}",
                expected_size.0,
                expected_size.1,
                self.composite.width(),
                self.composite.height()
            ));
        }
        let pixel_count = self
            .composite
            .width()
            .checked_mul(self.composite.height())
            .ok_or_else(|| "softwarePreview.frameSizeOverflow".to_owned())?;
        let Some(transfer) = self.transfer else {
            super::argb::preview_argb_into(&self.composite, self.domain, output)?;
            return Ok(pixel_count);
        };
        let header_end = pixel_count
            .checked_add(5)
            .ok_or_else(|| "softwarePreview.frameSizeOverflow".to_owned())?;
        let tail_end = header_end
            .checked_add(pixel_count)
            .ok_or_else(|| "softwarePreview.frameSizeOverflow".to_owned())?;
        if output.len() < tail_end {
            return Err(format!(
                "softwarePreview.bufferTooSmall: expected {tail_end} values, holds {}",
                output.len()
            ));
        }
        super::argb::preview_argb_into(&self.composite, self.domain, output)?;
        let width = i32::try_from(self.composite.width()).map_err(|error| error.to_string())?;
        let height = i32::try_from(self.composite.height()).map_err(|error| error.to_string())?;
        output[pixel_count..header_end].copy_from_slice(&[0, width, height, 0, 0]);
        let words = super::program_words::encode_words_into(
            &self.composite,
            self.domain,
            transfer,
            &mut output[header_end..tail_end],
        )?;
        Ok(words.map_or(pixel_count, |count| header_end + count))
    }
}

#[cfg(target_os = "android")]
pub(crate) fn mastered_frame(
    project: &Project,
    time_us: Us,
    sources: &mut crate::render::sources::Sources,
    origin: &dyn crate::render::sources::Origin,
    text: &super::decoded::TextRaster<'_>,
    use_proxies: bool,
    output_height: Option<usize>,
    transfer: Option<crate::model::ColourTransfer>,
) -> Result<MasteredFrame, String> {
    let size = mastered_size(active_sequence(project)?, output_height)?;
    let needs = needs_with_proxies(project, time_us, size, use_proxies)?;
    let source = managed_source(needs, sources, origin, text, use_proxies)?;
    let (composite, domain, degraded) =
        super::frame::preview_composite_with_status(project, time_us, size, &source)?;
    Ok(MasteredFrame {
        composite,
        domain,
        transfer: transfer.filter(|_| !(degraded.matte || degraded.grade)),
        degraded,
    })
}

#[cfg(any(target_os = "android", test))]
fn mastered_size(
    sequence: &Sequence,
    output_height: Option<usize>,
) -> Result<(usize, usize), String> {
    let Some(height) = output_height else {
        return Ok(preview_size(sequence));
    };
    if height == 0 {
        return Err("softwarePreview.invalidOutputHeight".into());
    }
    let size = crate::export::geometry::scaled_to_height(
        crate::export::geometry::Size {
            width: i64::from(sequence.width),
            height: i64::from(sequence.height),
        },
        Some(i64::try_from(height).map_err(|error| error.to_string())?),
    );
    Ok((
        usize::try_from(size.width).map_err(|error| error.to_string())?,
        usize::try_from(size.height).map_err(|error| error.to_string())?,
    ))
}

#[cfg(target_os = "android")]
pub(super) fn viewer_source<'a>(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    sources: &mut crate::render::sources::Sources,
    origin: &dyn crate::render::sources::Origin,
    text: &'a super::decoded::TextRaster<'a>,
) -> Result<Decoded<'a>, String> {
    let needs = needs(project, time_us, size)?;
    managed_source(needs, sources, origin, text, false)
}

#[cfg(target_os = "android")]
pub(super) fn managed_source<'a>(
    needs: Vec<SourceNeed>,
    sources: &mut crate::render::sources::Sources,
    origin: &dyn crate::render::sources::Origin,
    text: &'a super::decoded::TextRaster<'a>,
    use_proxies: bool,
) -> Result<Decoded<'a>, String> {
    let frames = sources.frames(origin, &needs)?;
    let frames = needs
        .into_iter()
        .zip(frames)
        .map(|(need, frame)| {
            (
                need.media_id,
                need.source_us,
                need.reversed,
                need.signal,
                frame,
            )
        })
        .collect();
    Ok(Decoded {
        frames,
        text: Some(text),
        use_proxies,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::hdr::pq_oetf;
    use crate::color::master::Master;
    use crate::compositor::Domain;
    use crate::model::{ColourStandard, ColourTags, ColourTransfer};
    use crate::render::fault::{Intent, Session};
    use crate::render::software::{render_delivery_observed, render_preview_at};
    use serde_json::json;

    #[test]
    fn hdr_tail_offset_requires_a_complete_requested_tail() {
        assert_eq!(hdr_tail_offset(true, 4, 13, 13), Some(4));
        assert_eq!(hdr_tail_offset(true, 4, 13, 4), None);
        assert_eq!(hdr_tail_offset(true, 4, 13, 12), None);
        assert_eq!(hdr_tail_offset(false, 4, 4, 4), None);
    }

    #[test]
    fn external_program_size_uses_the_display_limit_instead_of_local_preview_size() {
        let sequence = crate::model::Sequence {
            width: 1920,
            height: 1080,
            ..crate::model::Sequence::default()
        };

        assert_eq!(mastered_size(&sequence, Some(900)), Ok((1600, 900)));
        assert_eq!(mastered_size(&sequence, Some(1440)), Ok((1920, 1080)));
        assert_eq!(mastered_size(&sequence, None), Ok((960, 540)));
    }

    #[test]
    fn managed_sdr_dissolve_uses_the_same_linear_mix_for_sdr_and_pq_delivery() {
        let mut project: Project = serde_json::from_value(json!({
            "activeSequenceId": "main",
            "media": [
                {"id": "white", "kind": "video", "uri": "white.mp4", "durationUs": 1_000_000},
                {"id": "black", "kind": "video", "uri": "black.mp4", "durationUs": 1_000_000}
            ],
            "sequences": [{
                "id": "main", "width": 1, "height": 1, "colourPolicy": {"intent": "rec709"},
                "tracks": [{"id": "v", "clips": [
                    {"id": "a", "mediaId": "white", "durationUs": 1_000_000},
                    {"id": "b", "mediaId": "black", "startUs": 1_000_000, "durationUs": 1_000_000,
                        "transitionIn": {"kind": "crossDissolve", "durationUs": 1_000_000}}
                ]}]
            }]
        }))
        .expect("SDR dissolve fixture");
        let time_us = 1_500_000;
        let size = (1, 1);
        let source = Decoded::new(vec![
            (
                "white".into(),
                999_999,
                false,
                Default::default(),
                Frame::from_fn(1, 1, |_, _| [1.0; 4]),
            ),
            (
                "black".into(),
                500_000,
                false,
                Default::default(),
                Frame::from_fn(1, 1, |_, _| [0.0, 0.0, 0.0, 1.0]),
            ),
        ]);
        let preview = render_preview_at(&project, time_us, size, &source).expect("preview");
        let render = |transfer| {
            render_delivery_observed(
                &project,
                time_us,
                size,
                &source,
                &mut Session::new(Intent::Export),
                transfer,
            )
            .expect("delivery")
        };
        assert_eq!(preview, render(ColourTransfer::Sdr));
        assert!((preview.pixel(0, 0)[0] - 0.705_515).abs() < 1e-5);
        assert!((render(ColourTransfer::Pq).pixel(0, 0)[0] - 0.509_573).abs() < 1e-5);
        let gpu = crate::render::gles::frame_plan(&project, time_us, size, false, true)
            .expect("GPU plan");
        assert_eq!(gpu.output.domain, Domain::Mastered(Master::Sdr));
        project.sequences[0].tracks[0].clips[0].enabled = false;
        let preview =
            render_preview_at(&project, time_us, size, &source).expect("disabled tail preview");
        assert_eq!(preview.pixel(0, 0), [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn managed_sdr_preview_matches_delivery_on_an_hdr_insert() {
        let project = serde_json::from_value(json!({
            "activeSequenceId": "main",
            "media": [{
                "id": "pq", "kind": "video", "uri": "pq.mp4", "durationUs": 1_000_000,
                "width": 1, "height": 1, "colour": {"standard": "BT2020", "transfer": "PQ"}
            }],
            "sequences": [{
                "id": "main", "width": 1, "height": 1, "colourPolicy": {"intent": "rec709"},
                "tracks": [{"id": "v", "clips": [{"id": "c", "mediaId": "pq", "durationUs": 1_000_000}]}]
            }]
        })).expect("SDR sequence with a PQ insert");
        let size = (1, 1);
        let code = pq_oetf(203.0) as f32;
        let source =
            Frame::from_fn(1, 1, |_, _| [code, code, code, 1.0]).with_colour(Some(ColourTags {
                standard: ColourStandard::Bt2020,
                transfer: ColourTransfer::Pq,
            }));
        let source = Decoded::new(vec![(
            "pq".to_owned(),
            0,
            false,
            Default::default(),
            source,
        )]);
        let preview = render_preview_at(&project, 0, size, &source).expect("software preview");
        let mut session = Session::new(Intent::Export);
        let delivery = render_delivery_observed(
            &project,
            0,
            size,
            &source,
            &mut session,
            ColourTransfer::Sdr,
        )
        .expect("SDR delivery");
        let gpu =
            crate::render::gles::frame_plan(&project, 0, size, false, true).expect("GPU plan");
        assert_eq!(gpu.output.domain, Domain::Mastered(Master::Sdr));
        assert_eq!(preview, delivery);
        assert!((preview.pixel(0, 0)[0] - 0.9710).abs() < 0.001);
    }
}
