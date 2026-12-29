use super::EditError;
use super::rules::{position_of, resolve_id};
use crate::model::{Marker, Project, Sequence};

pub fn add(
    project: &mut Project,
    sequence: &mut Sequence,
    mut marker: Marker,
) -> Result<(), EditError> {
    ensure_time_valid(&marker)?;
    marker.id = resolve_id(project, marker.id, "marker", |_, candidate| {
        sequence.markers.iter().any(|m| m.id == candidate)
    })?;
    sequence.markers.push(marker);
    Ok(())
}

pub fn update(sequence: &mut Sequence, marker: Marker) -> Result<(), EditError> {
    ensure_time_valid(&marker)?;
    let slot = position_of(&sequence.markers, "marker", &marker.id, |m| m.id.as_str())?;
    sequence.markers[slot] = marker;
    Ok(())
}

pub fn remove(sequence: &mut Sequence, marker_id: &str) -> Result<(), EditError> {
    let slot = position_of(&sequence.markers, "marker", marker_id, |m| m.id.as_str())?;
    sequence.markers.remove(slot);
    Ok(())
}

fn ensure_time_valid(marker: &Marker) -> Result<(), EditError> {
    if marker.time_us < 0 {
        return Err(EditError::Invalid("marker time must not be negative"));
    }
    Ok(())
}
