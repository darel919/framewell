use crate::model::Project;
use crate::render::frame_evidence::{self, FaultStatus, FrameEvidence, FrameFacts};
use crate::render::output::active_sequence;
use serde::{Serialize, Serializer};
use std::time::SystemTime;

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
    luts: Vec<LutStamp>,
    proxies: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LutStamp {
    path: String,
    len: u64,
    modified: SystemTime,
}

impl LutStamp {
    fn of(path: &str) -> Result<Self, String> {
        let metadata = std::fs::metadata(path)
            .map_err(|error| format!("LUT {path} cannot be read: {error}"))?;
        let modified = metadata
            .modified()
            .map_err(|error| format!("LUT {path} has no modification time: {error}"))?;
        Ok(Self {
            path: path.to_owned(),
            len: metadata.len(),
            modified,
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

fn proxy_digest(project: &Project) -> Result<String, String> {
    let sequence = active_sequence(project)?;
    let stamps = sequence
        .tracks
        .iter()
        .flat_map(|track| &track.clips)
        .filter_map(|clip| clip.media_id.as_deref())
        .filter_map(|media_id| project.media.iter().find(|media| media.id == media_id))
        .filter_map(|media| media.proxy_path.as_deref())
        .map(|path| format!("{path}@{}", frame_evidence::file_stamp(path)))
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
    fn a_proxy_replaced_at_the_same_path_refreshes_the_identity() {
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
        std::fs::write(&path, b"proxy-two, longer").expect("replace the proxy");
        let replaced = cache
            .of(&project_with_proxy(7, &path_text))
            .expect("identity");
        let _ = std::fs::remove_file(&path);
        assert_ne!(replaced.plan_hash, original.plan_hash);
    }

    #[test]
    fn a_lut_rewritten_at_the_same_path_refreshes_the_plan_hash() {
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
        std::fs::write(&path, "LUT_3D_SIZE 2\n0 0 1\n1 1 1\n").expect("rewrite the LUT");
        let rewritten = cache
            .of(&project_with_lut(7, &path_text))
            .expect("identity");
        let _ = std::fs::remove_file(&path);
        assert_ne!(rewritten.plan_hash, original.plan_hash);
    }
}
