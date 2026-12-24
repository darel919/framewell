use super::EditError;
use super::rules::{ensure_frame_format, position_of, resolve_id};
use crate::model::{Project, Sequence, Track, TrackKind};
use std::mem::replace;

pub struct SequenceFormat {
    pub fps_num: u32,
    pub fps_den: u32,
    pub width: u32,
    pub height: u32,
}

pub fn add(project: &mut Project, name: String, format: SequenceFormat) -> Result<(), EditError> {
    ensure_name(&name)?;
    ensure_frame_format(format.fps_num, format.fps_den, format.width, format.height)?;
    let id = new_id(project)?;
    let tracks = starting_tracks(project);
    let sequence = Sequence {
        id,
        name,
        fps_num: format.fps_num,
        fps_den: format.fps_den,
        width: format.width,
        height: format.height,
        tracks,
        markers: Vec::new(),
    };
    activate(project, sequence);
    Ok(())
}

pub fn duplicate(project: &mut Project, name: String) -> Result<(), EditError> {
    ensure_name(&name)?;
    let id = new_id(project)?;
    let copy = Sequence {
        id,
        name,
        fps_num: project.fps_num,
        fps_den: project.fps_den,
        width: project.width,
        height: project.height,
        tracks: project.tracks.clone(),
        markers: project.markers.clone(),
    };
    activate(project, copy);
    Ok(())
}

pub fn switch(project: &mut Project, sequence_id: &str) -> Result<(), EditError> {
    if project.sequence_id == sequence_id {
        return Ok(());
    }
    let slot = stored_slot(project, sequence_id)?;
    let target = project.sequences.remove(slot);
    activate(project, target);
    Ok(())
}

pub fn rename(project: &mut Project, sequence_id: &str, name: String) -> Result<(), EditError> {
    ensure_name(&name)?;
    if project.sequence_id == sequence_id {
        project.sequence_name = name;
        return Ok(());
    }
    let slot = stored_slot(project, sequence_id)?;
    project.sequences[slot].name = name;
    Ok(())
}

pub fn remove(project: &mut Project, sequence_id: &str) -> Result<(), EditError> {
    if project.sequence_id == sequence_id {
        let Some(next) = project.sequences.pop() else {
            return Err(EditError::Invalid("a project needs at least one sequence"));
        };
        load(project, next);
        return Ok(());
    }
    let slot = stored_slot(project, sequence_id)?;
    project.sequences.remove(slot);
    Ok(())
}

fn activate(project: &mut Project, target: Sequence) {
    let previous = load(project, target);
    project.sequences.push(previous);
}

fn load(project: &mut Project, target: Sequence) -> Sequence {
    Sequence {
        id: replace(&mut project.sequence_id, target.id),
        name: replace(&mut project.sequence_name, target.name),
        fps_num: replace(&mut project.fps_num, target.fps_num),
        fps_den: replace(&mut project.fps_den, target.fps_den),
        width: replace(&mut project.width, target.width),
        height: replace(&mut project.height, target.height),
        tracks: replace(&mut project.tracks, target.tracks),
        markers: replace(&mut project.markers, target.markers),
    }
}

fn stored_slot(project: &Project, sequence_id: &str) -> Result<usize, EditError> {
    position_of(&project.sequences, "sequence", sequence_id, |s| {
        s.id.as_str()
    })
}

fn new_id(project: &mut Project) -> Result<String, EditError> {
    resolve_id(project, String::new(), "sequence", |p, candidate| {
        p.sequence_id == candidate || p.sequences.iter().any(|s| s.id == candidate)
    })
}

fn ensure_name(name: &str) -> Result<(), EditError> {
    if name.trim().is_empty() {
        return Err(EditError::Invalid("a sequence needs a name"));
    }
    Ok(())
}

fn starting_tracks(project: &mut Project) -> Vec<Track> {
    [(TrackKind::Video, "V1"), (TrackKind::Audio, "A1")]
        .into_iter()
        .map(|(kind, label)| Track {
            id: project.alloc_id("track"),
            name: label.to_owned(),
            kind,
            ..Track::default()
        })
        .collect()
}
