use crate::color::lut::{CHANGED_RECORD, check_record};
use crate::color::still::{hdr_limitation, inspect_path};
use crate::export::content::element_name;
use crate::export::delivery::DeliveryTarget;
use crate::model::{Clip, ClipKind, ColourTransfer, MediaKind, Project};
use crate::reference::timeline::selection::media_of;

pub(super) fn lut_problem(project: &Project, clips: &[&Clip]) -> Option<String> {
    clips.iter().find_map(|clip| {
        let path = clip.lut_path.as_deref()?;
        let problem = lut_record_problem(path)?;
        let name = element_name(clip, media_of(project, clip));
        Some(format!("{name}: {problem}"))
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
) -> Option<String> {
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
        let report = inspect_path(&media.uri)?;
        let reason = hdr_limitation(&report)?;
        let name = element_name(clip, Some(media));
        Some(format!(
            "{name} cannot be delivered as HDR because {reason}. Replace it or deliver SDR."
        ))
    })
}

fn lut_record_problem(path: &str) -> Option<&'static str> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Some(CHANGED_RECORD);
    };
    check_record(path, &text).err()
}
