use super::Route;
use super::hold::RouteProblem;
use crate::color::lut::{MISSING_RECORD, check_record, stored_atlas_is_eight_bit};
use crate::color::still::{hdr_limitation, inspect_path};
use crate::export::colour::Reason;
use crate::export::content::element_name;
use crate::export::delivery::DeliveryTarget;
use crate::export::range::ExportRange;
use crate::model::{Clip, ClipKind, ColourTransfer, MediaKind, Project, Us};
use crate::playback::dissolve::{TailPiece, tail_pieces};
use crate::playback::held_frame::HeldBlock;
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::render::output::active_sequence;

pub(super) fn media3_held_frame(
    route: Route,
    project: &Project,
    window: Option<(Us, Us)>,
    range: Option<ExportRange>,
) -> Result<Route, String> {
    if route.unavailable || route.video.is_some() {
        return Ok(route);
    }
    Ok(match held_problem(project, window)? {
        Some(problem) => route.hold(problem, range),
        None => route,
    })
}

fn held_problem(
    project: &Project,
    window: Option<(Us, Us)>,
) -> Result<Option<RouteProblem>, String> {
    let window = window.unwrap_or((0, Us::MAX));
    let sequence = active_sequence(project)?;
    for index in track_list(project, TrackList::PictureTracks) {
        let Some(track) = sequence.tracks.get(index) else {
            continue;
        };
        for piece in tail_pieces(project, &track.id, window, false, false, true)? {
            let TailPiece::Hold {
                clip_index,
                block: Some(HeldBlock::FrameUnavailable),
                ..
            } = piece
            else {
                continue;
            };
            let clip = track
                .clips
                .get(clip_index)
                .ok_or("held frame clip is missing")?;
            let name = element_name(clip, media_of(project, clip));
            return Ok(Some(RouteProblem::HeldHdrFrame(name)));
        }
    }
    Ok(None)
}

pub(super) fn lut_problem(project: &Project, clips: &[&Clip]) -> Option<RouteProblem> {
    clips.iter().find_map(|clip| {
        let path = clip.lut_path.as_deref()?;
        let reason = lut_record_problem(path)?;
        let name = element_name(clip, media_of(project, clip));
        Some(RouteProblem::LutRecordInvalid(name, reason))
    })
}

pub(super) fn lut_precision_problem(
    project: &Project,
    clips: &[&Clip],
    target: &DeliveryTarget,
) -> Option<RouteProblem> {
    if target.colour_transfer() == ColourTransfer::Sdr {
        return None;
    }
    clips.iter().find_map(|clip| {
        let path = clip.lut_path.as_deref()?;
        if !stored_atlas_is_eight_bit(path) {
            return None;
        }
        let name = element_name(clip, media_of(project, clip));
        Some(RouteProblem::LutEightBitTexture(name))
    })
}

pub(super) fn lut_checkpoint(clips: &[&Clip]) -> Result<Option<String>, String> {
    let digests = clips
        .iter()
        .filter_map(|clip| clip.lut_path.as_deref())
        .map(crate::export::digest::of_file)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((!digests.is_empty()).then(|| {
        format!(
            "|lut-v1:{}",
            crate::export::digest::of_text(&digests.join("|"))
        )
    }))
}

pub(super) fn still_problem(
    project: &Project,
    clips: &[&Clip],
    target: &DeliveryTarget,
) -> Option<RouteProblem> {
    if target.colour_transfer() == ColourTransfer::Sdr {
        return None;
    }
    clips.iter().find_map(|clip| {
        if clip.kind != ClipKind::Media {
            return None;
        }
        let media = media_of(project, clip)?;
        if media.kind != MediaKind::Image {
            return None;
        }
        let limitation = match media.still_evidence.as_deref() {
            Some(evidence) => evidence.hdr_limitation(),
            None if media.uri.starts_with("content://") => {
                Some("its colour and HDR metadata were not inspected")
            }
            None => inspect_path(&media.uri).and_then(|report| hdr_limitation(&report)),
        };
        limitation?;
        Some(RouteProblem::StillHdrLimitation(element_name(
            clip,
            Some(media),
        )))
    })
}

fn lut_record_problem(path: &str) -> Option<Reason> {
    match std::fs::read_to_string(path) {
        Ok(text) => check_record(path, &text)
            .err()
            .map(|problem| match problem {
                MISSING_RECORD => Reason::Missing,
                _ => Reason::Mismatch,
            }),
        Err(_) => Some(Reason::Failed),
    }
}
