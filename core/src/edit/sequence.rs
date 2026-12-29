use super::EditError;
use super::duplicate::copy_sequence;
use super::rules::{ensure_frame_format, position_of, resolve_id};
use crate::model::{Project, Sequence, Track, TrackKind};

pub struct SequenceFormat {
    pub fps_num: u32,
    pub fps_den: u32,
    pub width: u32,
    pub height: u32,
}

pub fn slot(project: &Project, sequence_id: &str) -> Result<usize, EditError> {
    position_of(&project.sequences, "sequence", sequence_id, |s| {
        s.id.as_str()
    })
}

pub fn add(project: &mut Project, name: String, format: SequenceFormat) -> Result<(), EditError> {
    ensure_name(&name)?;
    ensure_frame_format(format.fps_num, format.fps_den, format.width, format.height)?;
    let id = new_id(project)?;
    let tracks = starting_tracks(project);
    project.sequences.push(Sequence {
        id: id.clone(),
        name,
        fps_num: format.fps_num,
        fps_den: format.fps_den,
        width: format.width,
        height: format.height,
        tracks,
        ..Sequence::default()
    });
    project.active_sequence_id = id;
    Ok(())
}

pub fn duplicate(project: &mut Project, sequence_id: &str, name: String) -> Result<(), EditError> {
    ensure_name(&name)?;
    let index = slot(project, sequence_id)?;
    let source = project.sequences[index].clone();
    let id = new_id(project)?;
    let copy = copy_sequence(project, &source, id.clone(), name);
    project.sequences.insert(index + 1, copy);
    project.active_sequence_id = id;
    Ok(())
}

pub fn switch(project: &mut Project, sequence_id: &str) -> Result<(), EditError> {
    slot(project, sequence_id)?;
    project.active_sequence_id = sequence_id.to_owned();
    Ok(())
}

pub fn rename(project: &mut Project, sequence_id: &str, name: String) -> Result<(), EditError> {
    ensure_name(&name)?;
    let index = slot(project, sequence_id)?;
    project.sequences[index].name = name;
    Ok(())
}

pub fn remove(project: &mut Project, sequence_id: &str) -> Result<(), EditError> {
    let index = slot(project, sequence_id)?;
    if project.sequences.len() == 1 {
        return Err(EditError::Invalid("a project needs at least one sequence"));
    }
    project.sequences.remove(index);
    if project.active_sequence_id == sequence_id {
        let next = index.min(project.sequences.len() - 1);
        project.active_sequence_id = project.sequences[next].id.clone();
    }
    Ok(())
}

fn new_id(project: &mut Project) -> Result<String, EditError> {
    resolve_id(project, String::new(), "sequence", |p, candidate| {
        p.sequences.iter().any(|s| s.id == candidate)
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
