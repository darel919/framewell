use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;

use super::Failure;
use super::manifest::{Entry, EntryKind, PROJECT_NAME, lut_path, media_path};
use crate::model::{Media, MediaKind, Project};
use crate::store::ProjectStore;

const FALLBACK_MEDIA_LABEL: &str = "a media file";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedSource {
    pub path: String,
    pub kind: EntryKind,
    pub source: String,
    pub label: String,
    pub size_hint: u64,
}

pub fn planned_sources(directory: &Path) -> Result<Vec<PlannedSource>, String> {
    if !directory.join(PROJECT_NAME).is_file() {
        return Err(Failure::MissingProject.into());
    }
    let (_, project, _) = ProjectStore::open(directory).map_err(|error| error.to_string())?;
    let mut sources = media_sources(&project);
    sources.extend(lut_sources(&project));
    Ok(sources)
}

pub fn rebase(
    directory: &Path,
    directory_uri: &str,
    entries: &[Entry],
) -> Result<Vec<Media>, String> {
    let (mut store, mut project, report) =
        ProjectStore::open(directory).map_err(|error| error.to_string())?;
    let original = project.clone();
    let root_uri = directory_uri.trim_end_matches('/');
    let media = references(entries, EntryKind::Media, |path| {
        format!("{root_uri}/{path}")
    });
    let luts = references(entries, EntryKind::Lut, |path| {
        directory.join(path).to_string_lossy().into_owned()
    });
    rebase_media(&mut project, &media)?;
    rebase_luts(&mut project, &luts)?;
    if project != original {
        if report.read_only {
            return Err(Failure::ProjectReadOnly.into());
        }
        store.save(&project).map_err(|error| error.to_string())?;
    }
    Ok(project
        .media
        .into_iter()
        .filter(|item| item.kind == MediaKind::Video)
        .collect())
}

fn media_sources(project: &Project) -> Vec<PlannedSource> {
    let mut seen = BTreeSet::new();
    project
        .media
        .iter()
        .filter(|item| seen.insert(item.uri.as_str()))
        .enumerate()
        .map(|(index, item)| PlannedSource {
            path: media_path(index, &item.name),
            kind: EntryKind::Media,
            source: item.uri.clone(),
            label: if item.name.trim().is_empty() {
                FALLBACK_MEDIA_LABEL.to_owned()
            } else {
                item.name.clone()
            },
            size_hint: item.size_bytes,
        })
        .collect()
}

fn lut_sources(project: &Project) -> Vec<PlannedSource> {
    let mut seen = BTreeSet::new();
    project
        .all_tracks()
        .flat_map(|track| &track.clips)
        .filter_map(|clip| clip.lut_path.as_deref())
        .filter(|path| seen.insert(*path))
        .enumerate()
        .map(|(index, path)| {
            let name = Path::new(path)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            PlannedSource {
                path: lut_path(index, &name),
                kind: EntryKind::Lut,
                source: path.to_owned(),
                label: name,
                size_hint: 0,
            }
        })
        .collect()
}

fn references(
    entries: &[Entry],
    kind: EntryKind,
    target: impl Fn(&str) -> String,
) -> BTreeMap<String, String> {
    entries
        .iter()
        .filter(|entry| entry.kind == kind)
        .filter_map(|entry| Some((entry.source.clone()?, target(&entry.path))))
        .collect()
}

fn rebase_media(
    project: &mut Project,
    references: &BTreeMap<String, String>,
) -> Result<(), Failure> {
    for item in &mut project.media {
        item.uri = references
            .get(&item.uri)
            .ok_or(Failure::MissingEntry)?
            .clone();
        item.proxy_path = None;
    }
    Ok(())
}

fn rebase_luts(
    project: &mut Project,
    references: &BTreeMap<String, String>,
) -> Result<(), Failure> {
    let clips = project
        .sequences
        .iter_mut()
        .flat_map(|sequence| &mut sequence.tracks)
        .flat_map(|track| &mut track.clips);
    for clip in clips {
        if let Some(path) = &clip.lut_path {
            clip.lut_path = Some(references.get(path).ok_or(Failure::MissingEntry)?.clone());
        }
    }
    Ok(())
}
