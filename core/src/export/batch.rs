use super::identity::Preset;
use super::naming;
use super::queue::{self, Draft, Refusal};
use super::stems::Stem;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Queued,
    Running,
    Done,
    Failed,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Done,
    Failed,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: String,
    pub output_name: String,
    pub status: Status,
    pub reason: Option<String>,
    pub sequence_id: String,
    pub snapshot_sha256: String,
    pub preset_id: String,
    #[serde(default)]
    pub hdr_override: Option<String>,
    pub video_bitrate: Option<i64>,
    pub audio_only: bool,
    pub start_us: i64,
    pub end_us: Option<i64>,
    pub stem: Option<Stem>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Batch {
    #[serde(default)]
    jobs: Vec<Job>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewJob {
    pub id: String,
    pub project_name: String,
    pub sequence_id: String,
    pub snapshot_sha256: String,
    pub preset: Preset,
    #[serde(default)]
    pub hdr_override: Option<String>,
    pub video_bitrate: Option<i64>,
    pub audio_only: bool,
    pub start_us: Option<i64>,
    pub end_us: Option<i64>,
    pub stem: Option<Stem>,
}

impl Batch {
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.trim().is_empty() {
            return Ok(Self::default());
        }
        serde_json::from_str(text)
            .map_err(|error| format!("The export queue could not be read: {error}"))
    }

    pub fn encode(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|error| error.to_string())
    }

    pub fn add(&mut self, new: NewJob) -> Result<Option<Refusal>, String> {
        if self.jobs.iter().any(|job| job.id == new.id) {
            return Err("The export job already exists.".into());
        }
        let audio_only = new.audio_only || new.stem.is_some();
        let preset_id = new.preset.id.clone();
        let admission = queue::admit(
            false,
            &Draft {
                sequence_id: new.sequence_id.clone(),
                snapshot_sha256: new.snapshot_sha256.clone(),
                preset: new.preset,
                hdr_override: new.hdr_override.clone(),
                audio_only,
                start_us: new.start_us,
                end_us: new.end_us,
            },
        );
        if admission.refusal.is_some() {
            return Ok(admission.refusal);
        }
        let taken: Vec<String> = self
            .jobs
            .iter()
            .map(|job| job.output_name.clone())
            .collect();
        let base = output_name(&new.project_name, audio_only, new.stem.as_ref());
        self.jobs.push(Job {
            id: new.id,
            output_name: naming::unique_name(&taken, &base),
            status: Status::Queued,
            reason: None,
            sequence_id: new.sequence_id,
            snapshot_sha256: new.snapshot_sha256,
            preset_id,
            hdr_override: new.hdr_override,
            video_bitrate: new.video_bitrate,
            audio_only,
            start_us: admission.start_us,
            end_us: admission.end_us,
            stem: new.stem,
        });
        Ok(None)
    }

    pub fn next(&mut self) -> Option<Job> {
        if let Some(running) = self.jobs.iter().find(|job| job.status == Status::Running) {
            return Some(running.clone());
        }
        let job = self
            .jobs
            .iter_mut()
            .find(|job| job.status == Status::Queued)?;
        job.status = Status::Running;
        job.reason = None;
        Some(job.clone())
    }

    pub fn finish(&mut self, id: &str, outcome: Outcome, reason: Option<String>) -> bool {
        let Some(job) = self.jobs.iter_mut().find(|job| job.id == id) else {
            return false;
        };
        job.status = match outcome {
            Outcome::Done => Status::Done,
            Outcome::Failed => Status::Failed,
            Outcome::Blocked => Status::Blocked,
        };
        job.reason = if outcome == Outcome::Done {
            None
        } else {
            reason
        };
        outcome != Outcome::Done
    }

    pub fn retry(&mut self, id: &str) -> Result<(), String> {
        let job = self
            .jobs
            .iter_mut()
            .find(|job| job.id == id)
            .ok_or("The export job no longer exists.")?;
        if !matches!(job.status, Status::Failed | Status::Blocked) {
            return Err("Only a failed or blocked export can be retried.".into());
        }
        job.status = Status::Queued;
        job.reason = None;
        Ok(())
    }

    pub fn remove(&mut self, id: Option<&str>, include_running: bool) -> Result<Vec<Job>, String> {
        let selects = |job: &Job| id.is_none_or(|id| job.id == id);
        if !include_running
            && self
                .jobs
                .iter()
                .any(|job| selects(job) && job.status == Status::Running)
        {
            return Err("The export is running. Cancel it instead.".into());
        }
        let (removed, kept): (Vec<Job>, Vec<Job>) = std::mem::take(&mut self.jobs)
            .into_iter()
            .partition(|job| selects(job));
        self.jobs = kept;
        Ok(removed)
    }

    pub fn recover(&mut self) -> Vec<String> {
        self.jobs
            .iter_mut()
            .filter(|job| job.status == Status::Running)
            .map(|job| {
                job.status = Status::Failed;
                job.reason = None;
                job.id.clone()
            })
            .collect()
    }
}

fn output_name(project_name: &str, audio_only: bool, stem: Option<&Stem>) -> String {
    match stem {
        Some(stem) => naming::stem_file_name(project_name, &stem.track_name),
        None if audio_only => naming::audio_file_name(project_name),
        None => naming::gallery_file_name(project_name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Rate;

    const SNAPSHOT: &str = "3a7bd3e2360a3d29eea436fcfb7e44c735d117c42d1c1835420b6b9942dd4f1b";

    fn new_job(id: &str, stem: Option<&str>) -> NewJob {
        NewJob {
            id: id.into(),
            project_name: "Trip".into(),
            sequence_id: "seq".into(),
            snapshot_sha256: SNAPSHOT.into(),
            preset: Preset {
                id: "h264-1080p-30".into(),
                video_mime: "video/avc".into(),
                video_bitrate: 12_000_000,
                frame_rate: Rate::new(30, 1).expect("30 fps is a valid rate"),
                hdr: false,
                short_edge: 1080,
                delivery: None,
            },
            hdr_override: None,
            video_bitrate: Some(12_000_000),
            audio_only: false,
            start_us: None,
            end_us: None,
            stem: stem.map(|name| Stem {
                track_id: format!("{name}-track"),
                track_name: name.into(),
            }),
        }
    }

    #[test]
    fn jobs_run_in_order_and_a_failed_job_can_be_retried() {
        let mut batch = Batch::default();
        assert_eq!(batch.add(new_job("one", None)), Ok(None));
        assert_eq!(batch.add(new_job("two", Some("Dialogue"))), Ok(None));
        let first = batch.next().expect("the first job is queued");
        assert_eq!(first.id, "one");
        assert!(batch.finish("one", Outcome::Failed, Some("Encoder lost".into())));
        let second = batch.next().expect("the second job is queued");
        assert_eq!(second.id, "two");
        assert!(second.audio_only);
        assert!(!batch.finish("two", Outcome::Done, None));
        assert_eq!(batch.next(), None);
        batch.retry("one").expect("a failed job can be retried");
        assert_eq!(batch.next().map(|job| job.id), Some("one".to_owned()));
    }

    #[test]
    fn each_output_gets_its_own_name_and_a_running_job_needs_cancel_to_remove() {
        let mut batch = Batch::default();
        batch
            .add(new_job("one", Some("Dialogue")))
            .expect("the job is valid");
        batch
            .add(new_job("two", Some("Dialogue")))
            .expect("the job is valid");
        assert_eq!(batch.jobs[0].output_name, "Trip - Dialogue.m4a");
        assert_eq!(batch.jobs[1].output_name, "Trip - Dialogue (2).m4a");
        batch.next();
        assert!(batch.remove(Some("one"), false).is_err());
        let removed = batch
            .remove(Some("one"), true)
            .expect("cancel removes a running job");
        assert_eq!(removed.len(), 1);
        assert_eq!(batch.jobs.len(), 1);
    }

    #[test]
    fn a_job_left_running_by_a_stopped_process_is_failed_and_not_restarted() {
        let mut batch = Batch::default();
        batch.add(new_job("one", None)).expect("the job is valid");
        batch.next();
        assert_eq!(batch.recover(), vec!["one".to_owned()]);
        assert_eq!(batch.jobs[0].status, Status::Failed);
        assert_eq!(batch.next(), None);
    }

    #[test]
    fn a_damaged_queue_is_refused_instead_of_being_dropped() {
        assert!(Batch::parse("{\"jobs\": [").is_err());
        assert_eq!(Batch::parse("").map(|batch| batch.jobs.len()), Ok(0));
    }

    #[test]
    fn queued_exports_keep_their_original_sequence_and_hdr_targets() {
        let mut hlg = new_job("one", None);
        hlg.hdr_override = Some("hlg".into());
        let mut pq = new_job("two", None);
        pq.sequence_id = "sequence-pq".into();
        pq.hdr_override = Some("pq".into());
        let mut batch = Batch::default();
        batch.add(hlg).expect("the HLG job is valid");
        batch.add(pq).expect("the PQ job is valid");
        let encoded = batch.encode().expect("queue serializes");
        let mut recovered = Batch::parse(&encoded).expect("queue round trips");
        let first = recovered.next().expect("first queued export");
        assert_eq!(first.sequence_id, "seq");
        assert_eq!(first.hdr_override.as_deref(), Some("hlg"));
        assert!(!recovered.finish("one", Outcome::Done, None));
        let second = recovered.next().expect("second queued export");
        assert_eq!(second.sequence_id, "sequence-pq");
        assert_eq!(second.hdr_override.as_deref(), Some("pq"));
    }

    #[test]
    fn a_policy_change_after_queueing_leaves_the_queued_job_on_its_captured_snapshot() {
        const CHANGED: &str = "3a7bd3e2360a3d29eea436fcfb7e44c735d117c42d1c1835420b6b9942dd4f1c";
        let mut batch = Batch::default();
        let mut captured = new_job("captured", None);
        captured.hdr_override = Some("pq".into());
        batch.add(captured).expect("the captured job is valid");
        let mut after_change = new_job("after-change", None);
        after_change.snapshot_sha256 = CHANGED.into();
        after_change.hdr_override = Some("hlg".into());
        batch.add(after_change).expect("the changed job is valid");
        let mut recovered =
            Batch::parse(&batch.encode().expect("queue serializes")).expect("queue round trips");
        let first = recovered.next().expect("the captured job runs first");
        assert_eq!(first.id, "captured");
        assert_eq!(first.snapshot_sha256, SNAPSHOT);
        assert_eq!(first.hdr_override.as_deref(), Some("pq"));
        assert!(!recovered.finish("captured", Outcome::Done, None));
        let second = recovered.next().expect("the changed job runs next");
        assert_eq!(second.snapshot_sha256, CHANGED);
        assert_eq!(second.hdr_override.as_deref(), Some("hlg"));
    }
}
