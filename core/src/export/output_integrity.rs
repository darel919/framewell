use super::audio_integrity;
use super::colour::{Observations, Reason, Source, finding};
use super::content::{HDR_METADATA_DISCLOSURE, dynamic_metadata_disclosure};
use super::delivery::DeliveryTarget;
use super::frame_evidence;
use super::geometry::Size;
use super::issue::{Issue, Reported};
use super::light;
use super::output_evidence::{OUTPUT_EVIDENCE_VERSION, OutputEvidence, segment_frames, tag_rows};
use super::timeline::{Expectation, Facts, Timeline};
use super::timing::{MICROS_PER_SECOND, time_us};
use crate::model::{Project, Rate};
use crate::render::fault::Substitution;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CheckRequest {
    expectation: Expectation,
    timeline: Facts,
    compatibility_project: Option<Project>,
    #[serde(default)]
    report: bool,
}

pub fn check(request: &str, video_us: Vec<i64>, audio_us: Vec<i64>) -> Result<Value, String> {
    let request: CheckRequest = serde_json::from_str(request).map_err(|e| e.to_string())?;
    let expected = request.expectation;
    let mut timeline = Timeline {
        video_us,
        audio_us,
        facts: request.timeline,
    };
    timeline.video_us.sort_unstable();
    let issue = first_issue(&expected, &timeline);
    let reported = issue
        .as_ref()
        .map(|issue| Reported::of(issue, expected.range, expected.route.as_deref()));
    if !request.report {
        return serde_json::to_value(reported).map_err(|e| e.to_string());
    }
    let facts = &timeline.facts.evidence;
    let tags = expected.target.as_ref().map_or_else(Vec::new, |target| {
        tag_rows(target, facts.file.as_ref(), facts.android.as_ref())
    });
    serde_json::to_value(OutputEvidence {
        version: OUTPUT_EVIDENCE_VERSION,
        target: expected.target.as_ref(),
        tags,
        file: facts.file.as_ref(),
        android: facts.android.as_ref(),
        decode: facts.decode.as_ref(),
        faults: &facts.faults,
        encoder: facts.encoder.as_ref(),
        frame_evidence: frame_evidence::for_report(
            &timeline,
            &expected.segments,
            expected.range,
            request.compatibility_project.as_ref(),
        ),
        first_frame_evidence: facts
            .encoder
            .as_ref()
            .and_then(|encoder| encoder.get("firstFrameEvidence"))
            .cloned(),
        segment_frames: segment_frames(&expected.segments),
        render_decision: expected.render_decision.as_ref(),
        range: expected.range,
        route: expected.route.as_deref(),
        segment: expected.segment,
        segments: &expected.segments,
        final_mux: expected.segment.is_none(),
        metadata_disclosure: expected
            .target
            .as_ref()
            .filter(|target| target.depth > 8)
            .map(|_| HDR_METADATA_DISCLOSURE),
        dynamic_metadata_disclosure: dynamic_metadata_disclosure(
            expected.source_facts.iter().map(|fact| &fact.evidence),
        ),
        decision: if issue.is_some() { "hold" } else { "pass" },
        issue: reported.as_ref(),
        lossy: lossy_record(&expected),
    })
    .map_err(|e| e.to_string())
}

fn lossy_record(expected: &Expectation) -> Value {
    expected
        .render_decision
        .as_ref()
        .and_then(|decision| decision.get("lossy"))
        .filter(|record| !record.is_null())
        .cloned()
        .unwrap_or_else(|| {
            let verdict = if expected.target.is_some() {
                "unavailable"
            } else {
                "notApplicable"
            };
            json!({ "verdict": verdict, "disclosure": null })
        })
}

fn first_issue(expected: &Expectation, timeline: &Timeline) -> Option<Issue> {
    let video = &timeline.video_us;
    let evidence = &timeline.facts.evidence;
    if let Some(issue) = faulted_issue(evidence) {
        return Some(issue);
    }
    frame_count_issue(expected, video)
        .or_else(|| raster_issue(expected, timeline.facts.raster))
        .or_else(|| timing_issue(expected.rate, video))
        .or_else(|| duration_issue(expected, video))
        .or_else(|| audio_integrity::first_issue(expected, timeline, video))
        .or_else(|| {
            if expected.audio_only {
                return None;
            }
            let transfer = expected
                .target
                .as_ref()
                .map(DeliveryTarget::colour_transfer);
            let expected_light =
                light::for_transfer(transfer, expected.segments.iter().map(light::luminance_of));
            let finding = match &expected.target {
                Some(target) => evidence.first_issue(target, expected_light, video)?,
                None => finding(
                    "deliveryTarget",
                    "explicitTarget",
                    "unavailable",
                    Source::ExportPlan,
                    Reason::Missing,
                ),
            };
            Some(Issue::Delivery { finding })
        })
}

fn faulted_issue(evidence: &Observations) -> Option<Issue> {
    let first: Option<Substitution> = evidence
        .faults
        .first()
        .and_then(|fault| serde_json::from_value(fault.clone()).ok());
    match first {
        Some(refusal) => Some(Issue::required_stage(refusal)),
        None => evidence
            .fault_issue()
            .map(|finding| Issue::Delivery { finding }),
    }
}

fn frame_count_issue(expected: &Expectation, video: &[i64]) -> Option<Issue> {
    frame_count_mismatch(video.len() as i64, expected.frames)
}

pub fn frame_count_mismatch(found: i64, expected: i64) -> Option<Issue> {
    (found != expected).then_some(Issue::FrameCount { found, expected })
}

fn raster_issue(expected: &Expectation, found: Size) -> Option<Issue> {
    let expected_size = expected.raster?;
    (found != expected_size).then_some(Issue::Raster {
        found,
        expected: expected_size,
    })
}

fn timing_issue(rate: Rate, video: &[i64]) -> Option<Issue> {
    let anchor_us = *video.first()?;
    let frame_us = time_us(rate, 1);
    for (index, &at_us) in video.iter().enumerate() {
        if index > 0 && at_us == video[index - 1] {
            return Some(Issue::RepeatedFrame { at_us });
        }
        let offset_us = at_us - (anchor_us + time_us(rate, index as i64));
        if is_off_grid(rate, offset_us) {
            return Some(Issue::OffGridFrame {
                at_us,
                offset_us,
                frame_us: frame_us / 2,
            });
        }
    }
    None
}

fn is_off_grid(rate: Rate, offset_us: i64) -> bool {
    let (num, den) = rate.parts();
    2 * num * offset_us.abs() > MICROS_PER_SECOND * den
}

fn duration_issue(expected: &Expectation, video: &[i64]) -> Option<Issue> {
    let first = *video.first()?;
    let last = *video.last()?;
    let (num, den) = expected.rate.parts();
    let frame_scaled = MICROS_PER_SECOND * den;
    let actual_scaled = (last - first) * num + frame_scaled;
    let planned_scaled = expected.duration_us * num;
    if (actual_scaled - planned_scaled).abs() <= frame_scaled {
        return None;
    }
    Some(Issue::Duration {
        actual_us: actual_scaled / num,
        planned_us: expected.duration_us,
    })
}
