use super::range::ExportRange;
use super::timeline::Timeline;
use crate::model::Project;
use crate::render::frame_evidence::{
    self, FaultStatus, FrameEvidence, FrameFacts, lut_contents, source_ids,
};
use crate::render::software::plan::needs;
use serde_json::Value;

pub(super) fn describe(
    project: &Project,
    mut facts: FrameFacts,
    stage: &'static str,
    segment_pts_us: i64,
) -> Result<FrameEvidence, String> {
    facts.plan_hash = frame_evidence::plan_hash(project, &lut_contents(project)?)?;
    let mut evidence = FrameEvidence::describe(project, facts)?;
    evidence.stage = Some(stage);
    evidence.segment_pts_us = Some(segment_pts_us);
    Ok(evidence)
}

pub(super) fn for_report(
    timeline: &Timeline,
    segments: &[Value],
    range: Option<ExportRange>,
    compatibility_project: Option<&Project>,
) -> Option<Value> {
    let facts = &timeline.facts.evidence;
    if let Some(frame) = facts
        .encoder
        .as_ref()
        .and_then(|encoder| encoder.get("frameEvidence"))
    {
        return Some(frame.clone());
    }
    if let Some(segment) = segments.last() {
        return segment.get("frameEvidence").cloned();
    }
    let decode = facts.decode.as_ref()?;
    let project = compatibility_project?;
    let range = range?;
    let pts = decode.last_us?;
    let elapsed = pts.checked_sub(decode.first_us?)?;
    let time_us = range.start_us.checked_add(elapsed)?;
    let size = timeline.facts.raster;
    let dimensions = (size.width.try_into().ok()?, size.height.try_into().ok()?);
    if elapsed < 0 || time_us >= range.end_us || dimensions.0 == 0 || dimensions.1 == 0 {
        return None;
    }
    let frame = FrameFacts {
        time_us,
        dimensions,
        sampled_extent: None,
        plan_hash: 0,
        source_ids: source_ids(&needs(project, time_us, dimensions).ok()?),
        proxy_ids: Vec::new(),
        signal: None,
        precision: None,
        fault: FaultStatus::Unmeasured,
    };
    describe(project, frame, "decodedOutput", pts)
        .ok()
        .map(|evidence| evidence.to_json())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::output_integrity::check;
    use crate::model::Sequence;
    use crate::render::scopes::{plan::prepare, tap::Tap};
    use serde_json::json;

    #[test]
    fn last_encoder_input_uses_the_scope_identity_and_survives_mux_reporting() {
        let project = Project {
            active_sequence_id: "main".into(),
            sequences: vec![Sequence {
                id: "main".into(),
                revision: 7,
                ..Sequence::default()
            }],
            ..Project::default()
        };
        let scope = prepare(&project, Tap::Program, None, 100_000)
            .expect("scope plan")
            .evidence;
        let frame = describe(
            &project,
            FrameFacts {
                time_us: 100_000,
                dimensions: (1920, 1080),
                sampled_extent: None,
                plan_hash: 0,
                source_ids: Vec::new(),
                proxy_ids: Vec::new(),
                signal: None,
                precision: None,
                fault: FaultStatus::Clear,
            },
            "encoderInput",
            60_000,
        )
        .expect("encoder input evidence")
        .to_json();
        let scope = scope.to_json();
        for key in [
            "version",
            "sequenceId",
            "sequenceRevision",
            "timeUs",
            "frameIndex",
            "timebase",
            "planHash",
            "sourceIds",
            "proxyIds",
        ] {
            assert_eq!(frame[key], scope[key], "{key}");
        }
        assert_eq!(frame["dimensions"], json!({"width": 1920, "height": 1080}));
        assert_eq!(frame["sampledExtent"], Value::Null);
        assert_eq!(frame["segmentPtsUs"], 60_000);

        let mut request = json!({
            "report": true,
            "expectation": {
                "rate": {"num": 25, "den": 1},
                "durationUs": 40_000,
                "frames": 1,
                "hasAudio": false,
                "segment": 0
            },
            "timeline": {
                "audioSampleRate": 0,
                "audioChannels": 0,
                "raster": {"width": 1920, "height": 1080},
                "evidence": {"encoder": {"frameEvidence": frame}}
            }
        });
        let segment = check(&request.to_string(), vec![60_000], vec![]).expect("segment report");
        assert_eq!(segment["frameEvidence"], frame);
        request["expectation"]["segment"] = Value::Null;
        request["expectation"]["segments"] = json!([segment]);
        request["timeline"]["evidence"]["encoder"] = Value::Null;
        let mux = check(&request.to_string(), vec![60_000], vec![]).expect("final mux report");
        assert_eq!(mux["frameEvidence"], frame);
        assert_eq!(mux["segments"][0]["frameEvidence"], frame);
    }

    #[test]
    fn media3_frame_evidence_requires_an_observed_decoded_timestamp() {
        let mut request = json!({
            "report": true,
            "compatibilityProject": {
                "activeSequenceId": "main",
                "sequences": [{"id": "main"}]
            },
            "expectation": {
                "rate": {"num": 25, "den": 1},
                "durationUs": 80_000,
                "frames": 2,
                "hasAudio": false,
                "segment": 2,
                "range": {"startUs": 80_000, "endUs": 160_000}
            },
            "timeline": {
                "audioSampleRate": 0,
                "audioChannels": 0,
                "raster": {"width": 1280, "height": 720}
            }
        });
        let report = |request: &Value| {
            check(&request.to_string(), vec![10_000, 50_000], vec![]).expect("Media3 report")
        };
        assert_eq!(report(&request)["frameEvidence"], Value::Null);
        request["timeline"]["evidence"] = json!({
            "decode": {"samples": 2, "firstUs": 10_000, "lastUs": 50_000, "formatChanges": []}
        });
        let frame = &report(&request)["frameEvidence"];
        assert_eq!(frame["stage"], "decodedOutput");
        assert_eq!(frame["timeUs"], 120_000);
        assert_eq!(frame["segmentPtsUs"], 50_000);
        assert_eq!(frame["faultStatus"], "unmeasured");
        assert_eq!(frame["precision"], Value::Null);
    }
}
