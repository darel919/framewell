use super::EditError;
use super::rules::{check_media_fit, position_of, resolve_id};
use crate::model::{Bin, Media, Project};

pub(super) fn add_media(project: &mut Project, mut media: Media) -> Result<(), EditError> {
    ensure_bin_exists(project, media.bin_id.as_deref())?;
    media.id = resolve_id(project, media.id, "media", |p, candidate| {
        p.media.iter().any(|m| m.id == candidate)
    })?;
    project.media.push(media);
    Ok(())
}

pub(super) fn update_media(project: &mut Project, mut media: Media) -> Result<(), EditError> {
    ensure_bin_exists(project, media.bin_id.as_deref())?;
    let slot = position_of(&project.media, "media", &media.id, |m| m.id.as_str())?;
    ensure_clips_fit(project, &media)?;
    let previous = &project.media[slot];
    let fingerprint_changed = (
        previous.size_bytes,
        previous.modified_ms,
        &previous.edge_hash,
    ) != (media.size_bytes, media.modified_ms, &media.edge_hash);
    let original_changed = fingerprint_changed || previous.uri != media.uri;
    let evidence_changed = previous.colour_evidence != media.colour_evidence;
    let selected_track_changed =
        previous.selected_video_track_index != media.selected_video_track_index;
    let source_changed = original_changed || evidence_changed || selected_track_changed;
    media.input_override = previous.input_override.clone();
    media.accepted_input = if original_changed {
        None
    } else {
        previous.accepted_input.clone()
    };
    media.source_revision = previous.source_revision;
    if source_changed {
        media.source_revision = Some(previous.source_revision.unwrap_or(0).saturating_add(1));
    }
    if source_changed
        || previous.proxy_path != media.proxy_path
        || previous.offline != media.offline
    {
        mark_source_changed(project, &media.id);
    }
    let media_id = media.id.clone();
    project.media[slot] = media;
    if evidence_changed {
        project.release_held(&media_id, crate::model::DYNAMIC_HDR);
    }
    crate::interpretation::refresh_pending_for_media(project, &media_id);
    Ok(())
}

pub(super) fn mark_source_changed(project: &mut Project, media_id: &str) {
    for sequence in &mut project.sequences {
        if sequence
            .tracks
            .iter()
            .flat_map(|track| &track.clips)
            .any(|clip| clip.media_id.as_deref() == Some(media_id))
        {
            sequence.revision = sequence.revision.saturating_add(1);
        }
    }
}

fn ensure_clips_fit(project: &Project, media: &Media) -> Result<(), EditError> {
    for track in project.all_tracks() {
        for clip in track
            .clips
            .iter()
            .filter(|c| c.media_id.as_deref() == Some(media.id.as_str()))
        {
            check_media_fit(track, clip, media)?;
        }
    }
    Ok(())
}

pub(super) fn remove_media(project: &mut Project, media_id: &str) -> Result<(), EditError> {
    let slot = position_of(&project.media, "media", media_id, |m| m.id.as_str())?;
    let in_use = project
        .sequences
        .iter()
        .any(|sequence| super::voiceover_history::uses_media(sequence, media_id));
    if in_use {
        return Err(EditError::MediaInUse {
            media_id: media_id.to_owned(),
        });
    }
    project.media.remove(slot);
    Ok(())
}

pub(super) fn add_bin(project: &mut Project, mut bin: Bin) -> Result<(), EditError> {
    ensure_bin_exists(project, bin.parent_id.as_deref())?;
    bin.id = resolve_id(project, bin.id, "bin", |p, candidate| {
        p.bins.iter().any(|b| b.id == candidate)
    })?;
    project.bins.push(bin);
    Ok(())
}

pub(super) fn update_bin(project: &mut Project, bin: Bin) -> Result<(), EditError> {
    let slot = position_of(&project.bins, "bin", &bin.id, |b| b.id.as_str())?;
    ensure_bin_exists(project, bin.parent_id.as_deref())?;
    ensure_not_nested_in_itself(project, &bin)?;
    project.bins[slot] = bin;
    Ok(())
}

fn ensure_not_nested_in_itself(project: &Project, bin: &Bin) -> Result<(), EditError> {
    let mut ancestor = bin.parent_id.as_deref();
    for _ in 0..project.bins.len() {
        let Some(id) = ancestor else {
            return Ok(());
        };
        if id == bin.id {
            return Err(EditError::Invalid("a bin cannot be nested inside itself"));
        }
        ancestor = project
            .bins
            .iter()
            .find(|b| b.id == id)
            .and_then(|b| b.parent_id.as_deref());
    }
    Ok(())
}

pub(super) fn remove_bin(project: &mut Project, bin_id: &str) -> Result<(), EditError> {
    let slot = position_of(&project.bins, "bin", bin_id, |b| b.id.as_str())?;
    project.bins.remove(slot);
    for media in &mut project.media {
        if media.bin_id.as_deref() == Some(bin_id) {
            media.bin_id = None;
        }
    }
    for bin in &mut project.bins {
        if bin.parent_id.as_deref() == Some(bin_id) {
            bin.parent_id = None;
        }
    }
    Ok(())
}

fn ensure_bin_exists(project: &Project, bin_id: Option<&str>) -> Result<(), EditError> {
    match bin_id {
        Some(id) => position_of(&project.bins, "bin", id, |b| b.id.as_str()).map(|_| ()),
        None => Ok(()),
    }
}
