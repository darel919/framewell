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

pub(super) fn update_media(project: &mut Project, media: Media) -> Result<(), EditError> {
    ensure_bin_exists(project, media.bin_id.as_deref())?;
    let slot = position_of(&project.media, "media", &media.id, |m| m.id.as_str())?;
    ensure_clips_fit(project, &media)?;
    project.media[slot] = media;
    Ok(())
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
        .all_tracks()
        .flat_map(|t| &t.clips)
        .any(|c| c.media_id.as_deref() == Some(media_id));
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
