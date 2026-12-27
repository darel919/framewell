use crate::model::Project;
use crate::render::frame_evidence::{self, FaultStatus, FrameEvidence, FrameFacts};
use serde::{Serialize, Serializer};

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

pub fn program_identity(project: &Project) -> Result<FrameId, String> {
    let lut_digest = frame_evidence::lut_contents(project)?;
    let plan_hash = frame_evidence::plan_hash(project, &lut_digest)?;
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
