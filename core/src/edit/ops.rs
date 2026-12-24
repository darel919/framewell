use super::EditError;
use super::command::ClipMove;
use super::library::{add_bin, add_media, remove_bin, remove_media, update_bin, update_media};
use super::rules::{ensure_frame_format, ensure_unlocked, position_of, resolve_id, validate_clip};
use super::sequence::{self, SequenceFormat};
use super::{Command, clip, conform, insert, overwrite, rate, slide, trim};
use crate::model::{Marker, Project, Track, TrackKind};

pub fn apply(project: &mut Project, command: Command) -> Result<(), EditError> {
    let mut next = project.clone();
    dispatch(&mut next, command)?;
    *project = next;
    Ok(())
}

fn dispatch(project: &mut Project, command: Command) -> Result<(), EditError> {
    match command {
        Command::SetSequenceRate { fps_num, fps_den } => {
            rate::set_sequence_rate(project, fps_num, fps_den)
        }
        Command::SetProjectSettings {
            name,
            fps_num,
            fps_den,
            width,
            height,
        } => set_settings(project, name, fps_num, fps_den, width, height),
        Command::AddMedia { media } => add_media(project, media),
        Command::UpdateMedia { media } => update_media(project, media),
        Command::RemoveMedia { media_id } => remove_media(project, &media_id),
        Command::AddBin { bin } => add_bin(project, bin),
        Command::UpdateBin { bin } => update_bin(project, bin),
        Command::RemoveBin { bin_id } => remove_bin(project, &bin_id),
        Command::AddTrack { id, kind, name } => add_track(project, id, kind, name),
        Command::UpdateTrack { track } => update_track(project, track),
        Command::RemoveTrack { track_id } => remove_track(project, &track_id),
        Command::AddClip { track_id, clip } => clip::add(project, &track_id, clip),
        Command::Batch { commands } => commands
            .into_iter()
            .try_for_each(|command| dispatch(project, command)),
        Command::UpdateClip { clip } => clip::update(project, clip),
        Command::RemoveClip { clip_id, ripple } => clip::remove(project, &clip_id, ripple),
        Command::MoveClip {
            clip_id,
            track_id,
            start_us,
        } => clip::move_all(
            project,
            vec![ClipMove {
                clip_id,
                track_id,
                start_us,
            }],
        ),
        Command::MoveClips { moves } => clip::move_all(project, moves),
        Command::Split { clip_id, at_us } => clip::split(project, &clip_id, at_us),
        Command::InsertClips { at_us, placements } => {
            insert::insert_clips(project, at_us, placements)
        }
        Command::OverwriteClips { at_us, placements } => {
            overwrite::overwrite_clips(project, at_us, placements)
        }
        Command::Slide { clip_id, delta_us } => slide::slide(project, &clip_id, delta_us),
        Command::Trim {
            clip_id,
            edge,
            delta_us,
            mode,
        } => trim::trim(project, &clip_id, edge, delta_us, mode),
        Command::Slip { clip_id, delta_us } => clip::slip(project, &clip_id, delta_us),
        Command::SetSpeed { clip_id, speed } => clip::set_speed(project, &clip_id, speed),
        Command::SetClipConform { clip_id, mode } => {
            conform::set_clip_conform(project, &clip_id, mode)
        }
        Command::AddMarker { marker } => add_marker(project, marker),
        Command::AddMarkers { markers } => markers
            .into_iter()
            .try_for_each(|marker| add_marker(project, marker)),
        Command::UpdateMarker { marker } => update_marker(project, marker),
        Command::RemoveMarker { marker_id } => remove_marker(project, &marker_id),
        Command::AddSequence {
            name,
            fps_num,
            fps_den,
            width,
            height,
        } => sequence::add(
            project,
            name,
            SequenceFormat {
                fps_num,
                fps_den,
                width,
                height,
            },
        ),
        Command::DuplicateSequence { name } => sequence::duplicate(project, name),
        Command::SwitchSequence { sequence_id } => sequence::switch(project, &sequence_id),
        Command::RenameSequence { sequence_id, name } => {
            sequence::rename(project, &sequence_id, name)
        }
        Command::RemoveSequence { sequence_id } => sequence::remove(project, &sequence_id),
    }
}

fn set_settings(
    project: &mut Project,
    name: String,
    fps_num: u32,
    fps_den: u32,
    width: u32,
    height: u32,
) -> Result<(), EditError> {
    ensure_frame_format(fps_num, fps_den, width, height)?;
    rate::set_sequence_rate(project, fps_num, fps_den)?;
    project.name = name;
    project.width = width;
    project.height = height;
    Ok(())
}

fn add_track(
    project: &mut Project,
    id: String,
    kind: TrackKind,
    name: String,
) -> Result<(), EditError> {
    let id = resolve_id(project, id, "track", |p, candidate| {
        p.tracks.iter().any(|t| t.id == candidate)
    })?;
    project.tracks.push(Track {
        id,
        name,
        kind,
        ..Track::default()
    });
    Ok(())
}

fn update_track(project: &mut Project, mut track: Track) -> Result<(), EditError> {
    let slot = position_of(&project.tracks, "track", &track.id, |t| t.id.as_str())?;
    track.clips = std::mem::take(&mut project.tracks[slot].clips);
    for clip in &track.clips {
        validate_clip(&project.media, &track, clip)?;
    }
    ensure_ducking_source(project, &track)?;
    project.tracks[slot] = track;
    Ok(())
}

fn ensure_ducking_source(project: &Project, track: &Track) -> Result<(), EditError> {
    let Some(ducking) = track.ducking.as_ref() else {
        return Ok(());
    };
    if ducking.source_track_id == track.id {
        return Err(EditError::Invalid("a track cannot duck itself"));
    }
    position_of(&project.tracks, "track", &ducking.source_track_id, |t| {
        t.id.as_str()
    })
    .map(|_| ())
}

fn remove_track(project: &mut Project, track_id: &str) -> Result<(), EditError> {
    let slot = position_of(&project.tracks, "track", track_id, |t| t.id.as_str())?;
    ensure_unlocked(&project.tracks[slot])?;
    project.tracks.remove(slot);
    for track in &mut project.tracks {
        if track
            .ducking
            .as_ref()
            .is_some_and(|d| d.source_track_id == track_id)
        {
            track.ducking = None;
        }
    }
    Ok(())
}

fn add_marker(project: &mut Project, mut marker: Marker) -> Result<(), EditError> {
    ensure_marker_time_valid(&marker)?;
    marker.id = resolve_id(project, marker.id, "marker", |p, candidate| {
        p.markers.iter().any(|m| m.id == candidate)
    })?;
    project.markers.push(marker);
    Ok(())
}

fn update_marker(project: &mut Project, marker: Marker) -> Result<(), EditError> {
    ensure_marker_time_valid(&marker)?;
    let slot = position_of(&project.markers, "marker", &marker.id, |m| m.id.as_str())?;
    project.markers[slot] = marker;
    Ok(())
}

fn ensure_marker_time_valid(marker: &Marker) -> Result<(), EditError> {
    if marker.time_us < 0 {
        return Err(EditError::Invalid("marker time must not be negative"));
    }
    Ok(())
}

fn remove_marker(project: &mut Project, marker_id: &str) -> Result<(), EditError> {
    let slot = position_of(&project.markers, "marker", marker_id, |m| m.id.as_str())?;
    project.markers.remove(slot);
    Ok(())
}
