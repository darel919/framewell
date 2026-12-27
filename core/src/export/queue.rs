use super::digest;
use super::identity::{Preset, export_identity};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Refusal {
    Busy,
    RangeInvalid,
    SnapshotMissing,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Draft {
    pub sequence_id: String,
    pub snapshot_sha256: String,
    pub preset: Preset,
    #[serde(default)]
    pub hdr_override: Option<String>,
    pub audio_only: bool,
    pub start_us: Option<i64>,
    pub end_us: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Admission {
    pub refusal: Option<Refusal>,
    pub workspace_key: Option<String>,
    pub start_us: i64,
    pub end_us: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelPlan {
    pub discards_output: bool,
    pub deletes_workspace: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumePlan {
    pub software: bool,
    pub clears_failure: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TempDeleteDecision {
    Delete,
    Preserve,
    Retry,
}

pub fn admit(busy: bool, draft: &Draft) -> Admission {
    let start_us = draft.start_us.unwrap_or(0);
    let refusal = refusal(busy, draft, start_us);
    let workspace_key = refusal.is_none().then(|| workspace_key(draft, start_us));
    Admission {
        refusal,
        workspace_key,
        start_us,
        end_us: draft.end_us,
    }
}

pub fn cancel(has_job: bool, unpublished_output: bool) -> CancelPlan {
    CancelPlan {
        discards_output: has_job && unpublished_output,
        deletes_workspace: has_job,
    }
}

pub fn resume(failed: bool, software: bool, software_requested: bool) -> ResumePlan {
    ResumePlan {
        software: software || (failed && software_requested),
        clears_failure: failed,
    }
}

pub fn temp_delete_decision(
    current_name: Option<&str>,
    current_size: Option<i64>,
    temp_name: &str,
    expected_size: i64,
) -> TempDeleteDecision {
    match (current_name, current_size) {
        (Some(name), Some(size)) if name == temp_name && size < expected_size => {
            TempDeleteDecision::Delete
        }
        (Some(name), _) if name != temp_name => TempDeleteDecision::Preserve,
        (Some(_), Some(_)) => TempDeleteDecision::Preserve,
        _ => TempDeleteDecision::Retry,
    }
}

fn refusal(busy: bool, draft: &Draft, start_us: i64) -> Option<Refusal> {
    if busy {
        Some(Refusal::Busy)
    } else if !is_sha256_hex(&draft.snapshot_sha256) {
        Some(Refusal::SnapshotMissing)
    } else if start_us < 0 || draft.end_us.is_some_and(|end| end <= start_us) {
        Some(Refusal::RangeInvalid)
    } else {
        None
    }
}

fn workspace_key(draft: &Draft, start_us: i64) -> String {
    digest::of_text(&export_identity(
        &draft.snapshot_sha256,
        &draft.preset,
        draft.audio_only,
        start_us,
        draft.end_us,
        Some(&draft.sequence_id),
        draft.hdr_override.as_deref(),
    ))
}

fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Rate;

    const SNAPSHOT: &str = "3a7bd3e2360a3d29eea436fcfb7e44c735d117c42d1c1835420b6b9942dd4f1b";

    fn preset() -> Preset {
        Preset {
            id: "h264-1080p-30".into(),
            video_mime: "video/avc".into(),
            video_bitrate: 12_000_000,
            frame_rate: Rate::new(30, 1).expect("30 fps is a valid rate"),
            hdr: false,
            short_edge: 1080,
            delivery: None,
        }
    }

    fn draft(sequence_id: &str) -> Draft {
        Draft {
            sequence_id: sequence_id.into(),
            snapshot_sha256: SNAPSHOT.into(),
            preset: preset(),
            hdr_override: None,
            audio_only: false,
            start_us: None,
            end_us: None,
        }
    }

    #[test]
    fn a_second_job_is_refused_while_one_is_busy() {
        assert_eq!(admit(true, &draft("a")).refusal, Some(Refusal::Busy));
        assert_eq!(admit(false, &draft("a")).refusal, None);
    }

    #[test]
    fn an_invalid_window_or_snapshot_is_refused_before_a_workspace_exists() {
        let mut reversed = draft("a");
        reversed.start_us = Some(5_000_000);
        reversed.end_us = Some(5_000_000);
        let refused = admit(false, &reversed);
        assert_eq!(refused.refusal, Some(Refusal::RangeInvalid));
        assert_eq!(refused.workspace_key, None);

        let mut unsealed = draft("a");
        unsealed.snapshot_sha256 = "not-a-digest".into();
        assert_eq!(
            admit(false, &unsealed).refusal,
            Some(Refusal::SnapshotMissing)
        );
    }

    #[test]
    fn each_sequence_of_one_snapshot_gets_its_own_workspace() {
        let first = admit(false, &draft("seq-a")).workspace_key;
        let second = admit(false, &draft("seq-b")).workspace_key;
        assert!(first.is_some());
        assert_ne!(first, second);
        assert_eq!(first, admit(false, &draft("seq-a")).workspace_key);
    }

    #[test]
    fn hdr_delivery_target_is_part_of_the_workspace_identity() {
        let mut pq = draft("seq-a");
        pq.hdr_override = Some("pq".into());
        let mut hlg = draft("seq-a");
        hlg.hdr_override = Some("hlg".into());
        assert_ne!(
            admit(false, &pq).workspace_key,
            admit(false, &hlg).workspace_key
        );
    }

    #[test]
    fn a_missing_start_is_the_project_start_and_keeps_the_window_open() {
        let admitted = admit(false, &draft("a"));
        assert_eq!(admitted.start_us, 0);
        assert_eq!(admitted.end_us, None);
    }

    #[test]
    fn cancel_discards_only_an_unpublished_output_of_an_existing_job() {
        assert_eq!(
            cancel(true, true),
            CancelPlan {
                discards_output: true,
                deletes_workspace: true,
            }
        );
        assert_eq!(
            cancel(true, false),
            CancelPlan {
                discards_output: false,
                deletes_workspace: true,
            }
        );
        assert_eq!(
            cancel(false, true),
            CancelPlan {
                discards_output: false,
                deletes_workspace: false,
            }
        );
    }

    #[test]
    fn a_retry_clears_a_failure_and_only_a_failed_job_switches_renderer() {
        assert_eq!(
            resume(true, false, true),
            ResumePlan {
                software: true,
                clears_failure: true,
            }
        );
        assert_eq!(
            resume(false, false, true),
            ResumePlan {
                software: false,
                clears_failure: false,
            }
        );
        assert_eq!(
            resume(true, true, false),
            ResumePlan {
                software: true,
                clears_failure: true,
            }
        );
    }

    #[test]
    fn recovery_removes_only_short_named_temp_documents_and_preserves_complete_files() {
        assert_eq!(
            temp_delete_decision(
                Some(".framewell-job.partial"),
                Some(99),
                ".framewell-job.partial",
                100
            ),
            TempDeleteDecision::Delete
        );
        assert_eq!(
            temp_delete_decision(
                Some(".framewell-job.partial"),
                Some(100),
                ".framewell-job.partial",
                100
            ),
            TempDeleteDecision::Preserve
        );
        assert_eq!(
            temp_delete_decision(
                Some(".framewell-job.partial"),
                Some(101),
                ".framewell-job.partial",
                100
            ),
            TempDeleteDecision::Preserve
        );
        assert_eq!(
            temp_delete_decision(
                Some("final-export.mp4"),
                Some(99),
                ".framewell-job.partial",
                100
            ),
            TempDeleteDecision::Preserve
        );
        assert_eq!(
            temp_delete_decision(
                Some(".framewell-job.partial"),
                None,
                ".framewell-job.partial",
                100
            ),
            TempDeleteDecision::Retry
        );
        assert_eq!(
            temp_delete_decision(None, None, ".framewell-job.partial", 100),
            TempDeleteDecision::Retry
        );
    }
}
