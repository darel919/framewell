use super::renderer::{self, RendererRequest};
use super::software::plan::{self as software_plan, PlanRequest};
use super::{adjustment, audio_plan, ducking, gap, output, plan, retime};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MediaRequest {
    media: Box<crate::model::Media>,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Request {
    RendererChoices,
    AdvanceProbe(super::probe::Advance),
    ProbeTimings,
    #[cfg(target_os = "android")]
    GoldenReport(super::golden::ReportRequest),
    ProbeFillRate,
    #[cfg(target_os = "android")]
    RunProbe(super::probe::Run),
    OpenGlPreview(super::gles::PreviewRequest),
    ExternalSoftwarePreview(super::gles::PreviewRequest),
    PreviewRange(Box<super::hdr_display::RangeRequest>),
    WorkingSpaces(Box<super::hdr_display::HdrRequest>),
    SdrWorkingSpace,
    RendererEffective(RendererRequest),
    Media3SourceTrackAvailable(MediaRequest),
    RendererFailure(RendererRequest),
    SoftwarePlan(PlanRequest),
    RenderWindow(output::WindowRequest),
    OutputRate(output::RateRequest),
    GapImage(gap::GapRequest),
    StillDurationMs(gap::StillRequest),
    ClipVisual(plan::VisualRequest),
    LoadIdentity(plan::load::LoadRequest),
    GradePlan(plan::grade::GradeRequest),
    AudioShaping(audio_plan::ShapingRequest),
    Adjustments(adjustment::PlanRequest),
    AdjustmentsBeneath(adjustment::BeneathRequest),
    DuckingWindow,
    DuckingSources(ducking::sources::SourcesRequest),
    DuckingCurve(ducking::curve::CurveRequest),
    MotionPlan(retime::PlanRequest),
    MotionShaders,
    TransitionChoice(crate::edit::transition::ChoiceRequest),
    FaultHold(super::fault::HoldRequest),
    BeginMedia3Obligations(super::fault::ObligationPlan),
    FinishMedia3Obligations {
        ledger: super::fault::Ledger,
    },
    Media3Observe(super::fault::Media3Request),
    ScopeRoute(super::scopes::wire::RouteRequest),
    ReferenceCompare(Box<super::reference_frame::CompareRequest>),
    DiagnosticOverlays(super::reference_frame::DiagnosticRequest),
    DecodedSourceKey(Box<super::cache_identity::DecodedSourceRequest>),
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|e| e.to_string())?;
    Ok(match request {
        Request::AdvanceProbe(input) => super::probe::advance(input)?,
        Request::ProbeFillRate => json!(super::probe::fill_rate()),
        #[cfg(target_os = "android")]
        Request::GoldenReport(request) if request.manifest => super::golden::manifest(&request),
        #[cfg(target_os = "android")]
        Request::GoldenReport(request) => json!(super::golden::run(&request)),
        Request::ProbeTimings => super::probe::timings(),
        #[cfg(target_os = "android")]
        Request::RunProbe(input) => super::probe::run(input),
        Request::OpenGlPreview(request) => json!(request.supported()),
        Request::ExternalSoftwarePreview(request) => json!(request.supports_external_software()),
        Request::RendererChoices => json!(renderer::choices()),
        Request::PreviewRange(request) => {
            json!(super::hdr_display::preview_range(
                &request.project,
                request.software
            ))
        }
        Request::WorkingSpaces(request) => {
            let timeline = super::hdr_display::timeline_hdr(&request.project);
            json!(super::working_space::working_spaces(
                timeline,
                request
                    .clip
                    .as_ref()
                    .map_or(Default::default(), |clip| clip.lut_colour_space)
            ))
        }
        Request::SdrWorkingSpace => {
            json!(super::working_space::working_spaces(None, Default::default()).sdr)
        }
        Request::RendererEffective(request) => json!(renderer::preview(request)),
        Request::Media3SourceTrackAvailable(request) => {
            json!(renderer::media3_source_track_available(&request.media))
        }
        Request::RendererFailure(request) => json!(renderer::failure(request.renderer)),
        Request::SoftwarePlan(request) => software_plan::plan_json(request)?,
        Request::RenderWindow(request) => json!(output::render_window(request)?),
        Request::OutputRate(request) => json!(output::output_rate(request)?),
        Request::GapImage(request) => json!(gap::gap_image(request)?),
        Request::StillDurationMs(request) => json!(gap::still_duration_ms(request)),
        Request::ClipVisual(request) => json!(plan::visual_plan(request)),
        Request::LoadIdentity(request) => json!(plan::load::load_identity(request)),
        Request::GradePlan(request) => json!(plan::grade::grade_plan(request)),
        Request::AudioShaping(request) => json!(audio_plan::shaping_plan(request)),
        Request::Adjustments(request) => json!(adjustment::plan(request)?),
        Request::AdjustmentsBeneath(request) => json!(adjustment::beneath(request)),
        Request::DuckingWindow => json!(ducking::window()),
        Request::DuckingSources(request) => json!(ducking::sources::sources(request)?),
        Request::DuckingCurve(request) => json!(ducking::curve::curve(request)),
        Request::MotionPlan(request) => json!(retime::motion_plan(request)),
        Request::MotionShaders => json!(retime::motion_shaders()),
        Request::TransitionChoice(request) => json!(crate::edit::transition::chosen(request)),
        Request::FaultHold(request) => json!(super::fault::hold(request)),
        Request::BeginMedia3Obligations(request) => {
            json!(super::fault::begin_obligations(request)?)
        }
        Request::FinishMedia3Obligations { ledger } => {
            json!(super::fault::finish_obligations(ledger))
        }
        Request::Media3Observe(request) => json!(super::fault::media3_verdict(request)),
        Request::ScopeRoute(request) => super::scopes::wire::route(request)?,
        Request::ReferenceCompare(request) => json!(super::reference_frame::compare(*request)?),
        Request::DiagnosticOverlays(request) => json!(super::reference_frame::diagnostics(request)),
        Request::DecodedSourceKey(request) => json!(super::cache_identity::decoded_source_key(
            request.stage,
            &request.media,
            request.clip.as_ref(),
            request.time_us,
        )?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hold_reply(severity: &str) -> Value {
        call(json!({
            "op": "faultHold",
            "ledger": {
                "substitutions": [{
                    "clipId": "clip-a",
                    "stage": "grade",
                    "backend": "openGlEs",
                    "startUs": 0,
                    "endUs": 100,
                    "severity": severity,
                    "cause": "notDrawn",
                    "reason": "notDrawn"
                }]
            }
        }))
        .expect("fault hold request runs")
    }

    #[test]
    fn external_software_can_compose_legacy_pq_when_the_gpu_preview_cannot() {
        let mut project = json!({
            "activeSequenceId": "main",
            "media": [{
                "id": "pq", "kind": "video", "colour": {"standard": "BT2020", "transfer": "PQ"}
            }],
            "sequences": [{
                "id": "main", "colourPolicy": {"legacy": true}, "tracks": [{
                    "id": "v", "clips": [{"id": "c", "mediaId": "pq", "durationUs": 1000000}]
                }]
            }]
        });
        let supported = |op, project: &Value| {
            call(json!({"op": op, "project": project})).expect("preview capability")
        };
        assert_eq!(supported("openGlPreview", &project), json!(false));
        assert_eq!(supported("externalSoftwarePreview", &project), json!(true));
        project["media"] = json!([]);
        assert_eq!(supported("externalSoftwarePreview", &project), json!(false));
    }

    #[test]
    fn only_refused_stages_hold_a_publication() {
        assert_eq!(hold_reply("substituted"), Value::Null);
        assert_eq!(hold_reply("refused")["refusals"][0]["stage"], "grade");
    }
}
