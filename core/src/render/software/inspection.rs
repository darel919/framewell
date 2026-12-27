use super::{FrameSource, render_delivery_observed};
use crate::color::master::simulate_target;
use crate::compositor::Frame;
use crate::model::{ColourTransfer, Project, Us};
use crate::render::fault::{Intent, Session};

fn delivery_proof(
    project: &Project,
    time_us: Us,
    size: (usize, usize),
    source: &dyn FrameSource,
    transfer: ColourTransfer,
) -> Result<Frame, String> {
    let mut session = Session::new(Intent::Export);
    let target = render_delivery_observed(project, time_us, size, source, &mut session, transfer)?;
    check_stages(&session)?;
    Ok(target.converted(None, |rgb| simulate_target(transfer, rgb)))
}

fn check_stages(session: &Session) -> Result<(), String> {
    if let Some(reason) = session.ledger().first_error() {
        return Err(reason.code().to_owned());
    }
    Ok(())
}

#[cfg(target_os = "android")]
mod android {
    use super::*;
    use crate::model::ClipKind;
    use crate::reference::timeline::selection::{TrackList, media_of, track_list};
    use crate::render::hdr_display::{
        SequenceMaster, has_hdr_contributor_within, sequence_master, window_clips,
    };
    use crate::render::mastering::managed;
    use crate::render::output::active_sequence;
    use crate::render::reference_frame::Diagnostic;
    use crate::render::software::{argb_from_frame, render_diagnostics};
    use crate::render::software::{
        decoded::TextRaster,
        plan::{needs, preview_size},
        preview::managed_source,
    };
    use crate::render::sources::{Origin, Sources};
    use serde::Deserialize;

    #[derive(Clone, Copy, Deserialize)]
    #[serde(tag = "kind", rename_all = "camelCase")]
    pub(crate) enum Inspection {
        DeliveryProof { transfer: ColourTransfer },
        Overlay { overlay: Diagnostic },
    }

    pub(crate) fn inspect_frame(
        project: &Project,
        time_us: Us,
        inspection: Inspection,
        sources: &mut Sources,
        origin: &dyn Origin,
        text: &TextRaster<'_>,
    ) -> Result<Vec<i32>, String> {
        let sequence = active_sequence(project)?;
        let time_us = time_us.clamp(0, sequence.duration_us().saturating_sub(1).max(0));
        validate_route(project, time_us, inspection)?;
        let size = preview_size(sequence);
        if size
            .0
            .checked_mul(size.1)
            .is_none_or(|count| count > 1920 * 540)
        {
            return Err("The inspection raster exceeds the preview size limit".to_owned());
        }
        let source_needs = needs(project, time_us, size)?;
        let source = managed_source(source_needs, sources, origin, text, false)?;
        let frame = match inspection {
            Inspection::DeliveryProof { transfer } => {
                delivery_proof(project, time_us, size, &source, transfer)?
            }
            Inspection::Overlay { overlay } => {
                let mut session = Session::new(Intent::Diagnostic);
                let frame =
                    render_diagnostics(project, time_us, size, &source, &mut session, overlay)?;
                check_stages(&session)?;
                frame
            }
        };
        let mut pixels = vec![size.0 as i32, size.1 as i32];
        pixels.extend(argb_from_frame(&frame));
        Ok(pixels)
    }

    fn validate_route(
        project: &Project,
        time_us: Us,
        inspection: Inspection,
    ) -> Result<(), String> {
        let window = Some((time_us, time_us.saturating_add(1)));
        match inspection {
            Inspection::DeliveryProof { .. }
                if !managed(project) || sequence_master(project) == SequenceMaster::Unresolved =>
            {
                Err("Delivery proof requires a resolved managed sequence".to_owned())
            }
            Inspection::DeliveryProof { transfer }
                if !matches!(
                    transfer,
                    ColourTransfer::Sdr | ColourTransfer::Pq | ColourTransfer::Hlg
                ) =>
            {
                Err("Delivery proof requires a supported output transfer".to_owned())
            }
            Inspection::DeliveryProof { .. } => validate_proof_sources(project, window),
            Inspection::Overlay { .. }
                if !managed(project) && has_hdr_contributor_within(project, window) =>
            {
                Err("Diagnostics require a managed sequence for HDR source pixels".to_owned())
            }
            _ => Ok(()),
        }
    }

    fn validate_proof_sources(project: &Project, window: Option<(Us, Us)>) -> Result<(), String> {
        let sequence = active_sequence(project)?;
        let clips = track_list(project, TrackList::VisibleVideo)
            .into_iter()
            .filter_map(|index| sequence.tracks.get(index))
            .flat_map(|track| window_clips(track, window));
        for clip in clips {
            if clip.kind == ClipKind::Media
                && media_of(project, clip).is_none_or(|media| media.offline)
            {
                return Err("The delivery proof requires the original media".to_owned());
            }
            if let Some(path) = &clip.lut_path {
                let lut = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
                crate::color::lut::check_record(path, &lut).map_err(str::to_owned)?;
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "android")]
pub(crate) use android::{Inspection, inspect_frame};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::hdr::pq_oetf;
    use crate::model::ColourIntent;
    use crate::render::reference_frame::Diagnostic;
    use crate::render::software::{decoded::Decoded, render_diagnostics};
    use serde_json::json;

    #[test]
    fn proof_views_pq_delivery_pixels_and_export_refuses_diagnostic_overlays() {
        let mut project: Project = serde_json::from_value(json!({
            "activeSequenceId": "main",
            "media": [{"id": "sdr", "kind": "video", "durationUs": 1000000}],
            "sequences": [{"id": "main", "colourPolicy": {"intent": "rec709"}, "tracks": [{
                "id": "video", "clips": [{"id": "clip", "mediaId": "sdr", "durationUs": 1000000}]
            }]}]
        }))
        .expect("SDR project");
        let source = Decoded::new(vec![(
            "sdr".to_owned(),
            0,
            false,
            Default::default(),
            Frame::from_fn(1, 1, |_, _| [1.0; 4]),
        )]);
        let mut export = Session::new(Intent::Export);
        let target = render_delivery_observed(
            &project,
            0,
            (1, 1),
            &source,
            &mut export,
            ColourTransfer::Pq,
        )
        .expect("PQ delivery");
        assert!((f64::from(target.pixel(0, 0)[0]) - pq_oetf(203.0)).abs() < 1e-5);
        let proof = delivery_proof(&project, 0, (1, 1), &source, ColourTransfer::Pq)
            .expect("proof simulation");
        let expected = simulate_target(
            ColourTransfer::Pq,
            target.pixel(0, 0)[..3].try_into().expect("RGB"),
        );
        assert_eq!(&proof.pixel(0, 0)[..3], &expected);

        project.sequences[0].colour_policy.intent = ColourIntent::Pq;
        let mut sdr_export = Session::new(Intent::Export);
        let sdr_target = render_delivery_observed(
            &project,
            0,
            (1, 1),
            &source,
            &mut sdr_export,
            ColourTransfer::Sdr,
        )
        .expect("SDR delivery from a PQ master");
        let sdr_proof = delivery_proof(&project, 0, (1, 1), &source, ColourTransfer::Sdr)
            .expect("SDR proof simulation");
        let sdr_expected = simulate_target(
            ColourTransfer::Sdr,
            sdr_target.pixel(0, 0)[..3].try_into().expect("RGB"),
        );
        assert_eq!(&sdr_proof.pixel(0, 0)[..3], &sdr_expected);
        assert!(
            render_diagnostics(
                &project,
                0,
                (1, 1),
                &source,
                &mut export,
                Diagnostic::FalseColor
            )
            .is_err()
        );
    }
}
