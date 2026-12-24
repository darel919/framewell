use super::EditError;
use super::rules::ensure_unlocked;
use crate::model::{Clip, Project, Track};
use std::collections::{BTreeSet, HashSet};

pub fn edit_reach(
    project: &Project,
    seeds: &[usize],
    touches: impl Fn(&Clip) -> bool,
) -> Result<Vec<usize>, EditError> {
    let mut reach: BTreeSet<usize> = seeds.iter().copied().collect();
    loop {
        let linked = linked_ids(project, &reach, &touches);
        let joined: Vec<usize> = (0..project.tracks.len())
            .filter(|index| {
                !reach.contains(index)
                    && has_linked_touch(&project.tracks[*index], &linked, &touches)
            })
            .collect();
        if joined.is_empty() {
            break;
        }
        reach.extend(joined);
    }
    for &index in &reach {
        ensure_unlocked(&project.tracks[index])?;
    }
    Ok(reach.into_iter().collect())
}

fn linked_ids<'a>(
    project: &'a Project,
    reach: &BTreeSet<usize>,
    touches: &impl Fn(&Clip) -> bool,
) -> HashSet<&'a str> {
    reach
        .iter()
        .flat_map(|&index| &project.tracks[index].clips)
        .filter(|clip| touches(clip))
        .filter_map(|clip| clip.link_id.as_deref())
        .collect()
}

fn has_linked_touch(
    track: &Track,
    linked: &HashSet<&str>,
    touches: &impl Fn(&Clip) -> bool,
) -> bool {
    track.clips.iter().any(|clip| {
        touches(clip)
            && clip
                .link_id
                .as_deref()
                .is_some_and(|id| linked.contains(id))
    })
}
