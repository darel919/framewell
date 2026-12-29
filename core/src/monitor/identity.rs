use crate::model::Project;
use crate::render::frame_evidence::{self, FaultStatus, FrameEvidence, FrameFacts};
use crate::render::output::active_sequence;
use serde::{Serialize, Serializer};
use std::collections::BTreeSet;
use std::os::unix::fs::MetadataExt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameId {
    pub revision: u64,
    pub pts_us: i64,
    pub render: u64,
    #[serde(serialize_with = "plan_hash_hex")]
    pub plan_hash: u64,
}

impl FrameId {
    pub fn at(self, pts_us: i64, render: u64) -> Self {
        Self {
            pts_us,
            render,
            ..self
        }
    }
}

fn plan_hash_hex<S: Serializer>(plan_hash: &u64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&format!("{plan_hash:016x}"))
}

#[derive(Debug, Default)]
pub struct IdentityCache {
    entry: Option<(Key, FrameId)>,
}

impl IdentityCache {
    pub fn of(&mut self, project: &Project) -> Result<FrameId, String> {
        let key = Key::of(project)?;
        if let Some((cached, frame)) = &self.entry
            && *cached == key
        {
            return Ok(*frame);
        }
        let frame = program_identity(project)?;
        self.entry = Some((key, frame));
        Ok(frame)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Key {
    project: String,
    sequence: String,
    revision: u64,
    source_facts: Vec<SourceFactStamp>,
    luts: Vec<LutStamp>,
    proxies: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SourceFactStamp {
    id: String,
    uri: String,
    size_bytes: u64,
    modified_ms: i64,
    edge_hash: String,
    source_revision: Option<u64>,
    selected_video_track_index: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LutStamp {
    path: String,
    file: FileStamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FileStamp {
    len: u64,
    modified_seconds: i64,
    modified_nanoseconds: i64,
    device: u64,
    inode: u64,
    changed_seconds: i64,
    changed_nanoseconds: i64,
}

impl FileStamp {
    fn of(path: &str) -> Result<Self, std::io::Error> {
        let metadata = std::fs::metadata(path)?;
        Ok(Self {
            len: metadata.len(),
            modified_seconds: metadata.mtime(),
            modified_nanoseconds: metadata.mtime_nsec(),
            device: metadata.dev(),
            inode: metadata.ino(),
            changed_seconds: metadata.ctime(),
            changed_nanoseconds: metadata.ctime_nsec(),
        })
    }

    fn key(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}:{}:{}",
            self.len,
            self.modified_seconds,
            self.modified_nanoseconds,
            self.device,
            self.inode,
            self.changed_seconds,
            self.changed_nanoseconds
        )
    }
}

impl LutStamp {
    fn of(path: &str) -> Result<Self, String> {
        Ok(Self {
            path: path.to_owned(),
            file: FileStamp::of(path)
                .map_err(|error| format!("LUT {path} cannot be read: {error}"))?,
        })
    }
}

impl Key {
    fn of(project: &Project) -> Result<Self, String> {
        let sequence = active_sequence(project)?;
        Ok(Self {
            project: project.id.clone(),
            sequence: sequence.id.clone(),
            revision: sequence.revision,
            source_facts: source_facts(project, sequence),
            luts: sequence
                .tracks
                .iter()
                .flat_map(|track| &track.clips)
                .filter_map(|clip| clip.lut_path.as_deref())
                .map(LutStamp::of)
                .collect::<Result<Vec<_>, String>>()?,
            proxies: proxy_digest(project)?,
        })
    }
}

fn source_facts(project: &Project, sequence: &crate::model::Sequence) -> Vec<SourceFactStamp> {
    sequence
        .tracks
        .iter()
        .flat_map(|track| &track.clips)
        .filter_map(|clip| clip.media_id.as_ref())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|media_id| project.media.iter().find(|media| &media.id == media_id))
        .map(|media| SourceFactStamp {
            id: media.id.clone(),
            uri: media.uri.clone(),
            size_bytes: media.size_bytes,
            modified_ms: media.modified_ms,
            edge_hash: media.edge_hash.clone(),
            source_revision: media.source_revision,
            selected_video_track_index: media.selected_video_track_index,
        })
        .collect()
}

fn proxy_digest(project: &Project) -> Result<String, String> {
    let sequence = active_sequence(project)?;
    let stamps = sequence
        .tracks
        .iter()
        .flat_map(|track| &track.clips)
        .filter_map(|clip| clip.media_id.as_deref())
        .filter_map(|media_id| project.media.iter().find(|media| media.id == media_id))
        .filter_map(|media| media.proxy_path.as_deref())
        .map(|path| {
            let stamp =
                FileStamp::of(path).map_or_else(|_| "missing".to_owned(), |file| file.key());
            format!("{path}@{stamp}")
        })
        .collect::<Vec<_>>();
    Ok(stamps.join(","))
}

pub fn program_identity(project: &Project) -> Result<FrameId, String> {
    let lut_digest = frame_evidence::lut_contents(project)?;
    let contents = format!("{lut_digest}|{}", proxy_digest(project)?);
    let plan_hash = frame_evidence::plan_hash(project, &contents)?;
    let evidence = FrameEvidence::describe(
        project,
        FrameFacts {
            time_us: 0,
            dimensions: (0, 0),
            sampled_extent: None,
            plan_hash,
            source_ids: Vec::new(),
            proxy_ids: Vec::new(),
            signal: None,
            precision: None,
            fault: FaultStatus::Unmeasured,
        },
    )?;
    Ok(FrameId {
        revision: evidence.sequence_revision,
        pts_us: 0,
        render: 0,
        plan_hash: evidence.plan_hash,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Clip, Media, Sequence, Track};
    use std::path::Path;

    fn project(name: &str, revision: u64) -> Project {
        Project {
            name: name.into(),
            active_sequence_id: "main".into(),
            sequences: vec![Sequence {
                id: "main".into(),
                revision,
                ..Sequence::default()
            }],
            ..Project::default()
        }
    }

    fn project_with_lut(revision: u64, lut_path: &str) -> Project {
        let mut project = project("draft", revision);
        project.sequences[0].tracks = vec![Track {
            clips: vec![Clip {
                lut_path: Some(lut_path.into()),
                ..Clip::default()
            }],
            ..Track::default()
        }];
        project
    }

    fn project_with_source(revision: u64) -> Project {
        let mut project = project("draft", revision);
        project.media = vec![Media {
            id: "media-1".into(),
            uri: "content://media-1".into(),
            duration_us: 10_000,
            size_bytes: 10,
            modified_ms: 12,
            edge_hash: "fingerprint-a".into(),
            selected_video_track_index: Some(0),
            source_revision: Some(3),
            ..Media::default()
        }];
        project.sequences[0].tracks = vec![Track {
            clips: vec![Clip {
                media_id: Some("media-1".into()),
                duration_us: 5_000,
                ..Clip::default()
            }],
            ..Track::default()
        }];
        project
    }

    fn replace_with_same_size_and_modified_time(path: &Path, contents: &[u8]) {
        let original = std::fs::metadata(path).expect("original metadata");
        let modified = original.modified().expect("original modification time");
        let replacement = path.with_extension("replacement");
        std::fs::write(&replacement, contents).expect("write replacement");
        std::fs::OpenOptions::new()
            .write(true)
            .open(&replacement)
            .expect("open replacement")
            .set_times(std::fs::FileTimes::new().set_modified(modified))
            .expect("preserve modification time");
        let staged = std::fs::metadata(&replacement).expect("replacement metadata");
        assert_eq!(staged.len(), original.len());
        assert_eq!(
            staged.modified().expect("replacement modification time"),
            modified
        );
        std::fs::rename(replacement, path).expect("replace file");
        let replaced = std::fs::metadata(path).expect("replaced metadata");
        assert_eq!(replaced.len(), original.len());
        assert_eq!(
            replaced.modified().expect("replaced modification time"),
            modified
        );
    }

    #[test]
    fn a_program_event_with_an_unchanged_revision_reuses_the_cached_identity() {
        let mut cache = IdentityCache::default();
        let first = cache.of(&project("draft", 7)).expect("identity");
        let renamed = cache.of(&project("renamed", 7)).expect("identity");
        assert_eq!(renamed, first);
        let revised = cache.of(&project("renamed", 8)).expect("identity");
        assert_ne!(revised.plan_hash, first.plan_hash);
    }

    #[test]
    fn an_unchanged_revision_with_the_same_lut_file_reuses_the_cached_identity() {
        let path = std::env::temp_dir().join(format!(
            "framewell-identity-kept-{}.cube",
            std::process::id()
        ));
        let path_text = path.to_str().expect("UTF-8 temporary path").to_owned();
        std::fs::write(&path, "LUT_3D_SIZE 2\n0 0 0\n").expect("write the LUT");
        let mut cache = IdentityCache::default();
        let first = cache
            .of(&project_with_lut(7, &path_text))
            .expect("identity");
        let again = cache
            .of(&project_with_lut(7, &path_text))
            .expect("identity");
        let _ = std::fs::remove_file(&path);
        assert_eq!(again, first);
    }

    fn project_with_proxy(revision: u64, proxy_path: &str) -> Project {
        let mut project = project("draft", revision);
        project.media = vec![Media {
            id: "media-1".into(),
            proxy_path: Some(proxy_path.into()),
            ..Media::default()
        }];
        project.sequences[0].tracks = vec![Track {
            clips: vec![Clip {
                media_id: Some("media-1".into()),
                ..Clip::default()
            }],
            ..Track::default()
        }];
        project
    }

    #[test]
    fn a_proxy_replaced_at_the_same_path_and_file_stats_refreshes_the_identity() {
        let path = std::env::temp_dir().join(format!(
            "framewell-identity-proxy-{}.mp4",
            std::process::id()
        ));
        let path_text = path.to_str().expect("UTF-8 temporary path").to_owned();
        std::fs::write(&path, b"proxy-one").expect("write the proxy");
        let mut cache = IdentityCache::default();
        let original = cache
            .of(&project_with_proxy(7, &path_text))
            .expect("identity");
        replace_with_same_size_and_modified_time(&path, b"proxy-two");
        let replaced = cache
            .of(&project_with_proxy(7, &path_text))
            .expect("identity");
        let _ = std::fs::remove_file(&path);
        assert_ne!(replaced.plan_hash, original.plan_hash);
    }

    #[test]
    fn a_lut_replaced_at_the_same_path_and_file_stats_refreshes_the_plan_hash() {
        let path = std::env::temp_dir().join(format!(
            "framewell-identity-rewritten-{}.cube",
            std::process::id()
        ));
        let path_text = path.to_str().expect("UTF-8 temporary path").to_owned();
        std::fs::write(&path, "LUT_3D_SIZE 2\n0 0 0\n").expect("write the LUT");
        let mut cache = IdentityCache::default();
        let original = cache
            .of(&project_with_lut(7, &path_text))
            .expect("identity");
        replace_with_same_size_and_modified_time(&path, b"LUT_3D_SIZE 2\n0 0 1\n");
        let rewritten = cache
            .of(&project_with_lut(7, &path_text))
            .expect("identity");
        let _ = std::fs::remove_file(&path);
        assert_ne!(rewritten.plan_hash, original.plan_hash);
    }

    #[test]
    fn source_revision_and_fingerprint_changes_refresh_the_cached_identity() {
        let mut cache = IdentityCache::default();
        let original = cache.of(&project_with_source(7)).expect("identity");
        let mut revised = project_with_source(7);
        revised.media[0].source_revision = Some(4);
        let revision_changed = cache.of(&revised).expect("identity");
        assert_ne!(revision_changed.plan_hash, original.plan_hash);
        revised.media[0].edge_hash = "fingerprint-b".into();
        let fingerprint_changed = cache.of(&revised).expect("identity");
        assert_ne!(fingerprint_changed.plan_hash, revision_changed.plan_hash);
    }

    #[test]
    fn selected_track_change_without_colour_evidence_advances_media_and_sequence_revisions() {
        let mut project = project_with_source(7);
        assert!(project.media[0].colour_evidence.is_none());
        let mut cache = IdentityCache::default();
        let original = cache.of(&project).expect("identity");
        let sequence_revision = project.sequences[0].revision;
        let mut media = project.media[0].clone();
        media.selected_video_track_index = Some(1);
        crate::edit::apply(
            &mut project,
            crate::edit::Command::Project(crate::edit::ProjectEdit::UpdateMedia {
                media: Box::new(media),
            }),
        )
        .expect("update selected media track");
        assert_eq!(project.media[0].source_revision, Some(4));
        assert_eq!(project.sequences[0].revision, sequence_revision + 1);
        let updated = cache.of(&project).expect("updated identity");
        assert_ne!(updated.plan_hash, original.plan_hash);
    }
}
