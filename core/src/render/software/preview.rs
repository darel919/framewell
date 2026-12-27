use super::argb::{argb_from_frame, frame_from_argb};
use super::decoded::Decoded;
use super::frame::{Degraded, preview_with_status};
use super::plan::{SourceNeed, needs, needs_with_proxies, preview_size};
use super::source::SourceFrame;
#[cfg(test)]
use crate::compositor::Frame;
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

pub fn preview_frame(
    project: &Project,
    time_us: Us,
    pixels: &[i32],
) -> Result<(Vec<i32>, Degraded), String> {
    preview_frame_with_proxies(project, time_us, pixels, false)
}

pub fn preview_frame_with_proxies(
    project: &Project,
    time_us: Us,
    pixels: &[i32],
    use_proxies: bool,
) -> Result<(Vec<i32>, Degraded), String> {
    let size = preview_size(active_sequence(project)?);
    let sources = preview_needs_with_proxies(project, time_us, use_proxies)?;
    let decoded = decode_sources(&sources, pixels)?;
    let (frame, degraded) = preview_with_status(
        project,
        time_us,
        size,
        &Decoded::with_proxies(decoded, use_proxies),
    )?;
    Ok((argb_from_frame(&frame), degraded))
}

#[cfg(target_os = "android")]
pub(crate) fn mastered_frame(
    project: &Project,
    time_us: Us,
    sources: &mut crate::render::sources::Sources,
    origin: &dyn crate::render::sources::Origin,
    text: &super::decoded::TextRaster<'_>,
    use_proxies: bool,
    transfer: Option<crate::model::ColourTransfer>,
) -> Result<(Vec<i32>, Degraded), String> {
    let size = preview_size(active_sequence(project)?);
    let needs = needs_with_proxies(project, time_us, size, use_proxies)?;
    let source = managed_source(needs, sources, origin, text, use_proxies)?;
    let (composite, domain, degraded) =
        super::frame::preview_composite_with_status(project, time_us, size, &source)?;
    let words = transfer
        .filter(|_| !(degraded.matte || degraded.grade))
        .and_then(|transfer| super::program_words::encode_words(&composite, domain, transfer));
    let mut pixels = argb_from_frame(&super::frame::encode_preview(composite, domain));
    if let Some(words) = words {
        pixels
            .try_reserve_exact(words.len().saturating_add(5))
            .map_err(|error| error.to_string())?;
        pixels.extend([0, size.0 as i32, size.1 as i32, 0, 0]);
        pixels.extend(words);
    }
    Ok((pixels, degraded))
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
    if crate::render::mastering::managed(project)
        || crate::matting::has_visible(project)
        || needs.iter().any(|need| need.signal != Default::default())
    {
        return managed_source(needs, sources, origin, text, false);
    }
    let pixels = sources.pixels(origin, &needs)?;
    Ok(Decoded {
        frames: decode_sources(&needs, &pixels)?,
        text: Some(text),
        use_proxies: false,
    })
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

fn decode_sources(sources: &[SourceNeed], pixels: &[i32]) -> Result<Vec<SourceFrame>, String> {
    let expected: usize = sources
        .iter()
        .map(|source| source.width * source.height)
        .sum();
    if pixels.len() != expected {
        return Err(format!(
            "expected {expected} source pixels for this frame but received {}",
            pixels.len()
        ));
    }
    let mut offset = 0;
    sources
        .iter()
        .map(|source| {
            let count = source.width * source.height;
            let slice = &pixels[offset..offset + count];
            offset += count;
            frame_from_argb(source.width, source.height, slice)
                .map(|frame| {
                    (
                        source.media_id.clone(),
                        source.source_us,
                        source.reversed,
                        source.signal,
                        frame,
                    )
                })
                .ok_or_else(|| format!("source {} has no picture", source.media_id))
        })
        .collect()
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
