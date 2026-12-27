use super::axis::{Placed, markers};
use super::evidence::{Cadence, Evidence};
use super::gate::judge;
use super::plan::{Prepared, prepare};
use super::route::{Analysis, Route, Warning, warnings};
use super::signal::{Depth, Signal};
use super::tap::Tap;
use super::targets::{Target, chroma_targets};
use crate::model::{Project, Us};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteRequest {
    project: Box<Project>,
    tap: String,
    #[serde(default)]
    clip_id: Option<String>,
    time_us: Us,
    #[serde(default)]
    cadence: Option<String>,
    #[serde(default)]
    response_identity: Option<String>,
}

pub fn route(request: RouteRequest) -> Result<Value, String> {
    let tap =
        Tap::parse(&request.tap).ok_or_else(|| format!("unknown scope tap {}", request.tap))?;
    let cadence = parse_cadence(request.cadence.as_deref())?;
    let mut prepared = prepare(
        &request.project,
        tap,
        request.clip_id.as_deref(),
        request.time_us,
    )?;
    prepared.evidence.cadence = cadence;
    let mut value = route_json(&prepared);
    if let Some(response) = request.response_identity.as_deref() {
        value["verdict"] = json!(judge(&prepared.identity.key(), response).name());
    }
    Ok(value)
}

fn parse_cadence(name: Option<&str>) -> Result<Cadence, String> {
    match name {
        None => Ok(Cadence::Paused),
        Some(name) => Cadence::parse(name).ok_or_else(|| format!("unknown scope cadence {name}")),
    }
}

fn route_json(prepared: &Prepared<'_>) -> Value {
    let identity = prepared.identity.key();
    match prepared.route {
        Route::Unavailable(reason) => json!({
            "status": "unavailable",
            "tap": prepared.tap.name(),
            "reason": reason.name(),
            "identity": identity,
        }),
        Route::Analyze(analysis) => analyzed_json(prepared, analysis, &identity),
    }
}

fn analyzed_json(prepared: &Prepared<'_>, analysis: Analysis, identity: &str) -> Value {
    let mut value = json!({
        "status": "analyze",
        "tap": prepared.tap.name(),
        "identity": identity,
        "signal": analysis.signal.name(),
        "gamut": analysis.signal.gamut(),
        "depth": analysis.depth.bits(),
        "markers": markers_json(analysis.signal),
        "targets": targets_json(analysis.signal),
        "evidence": evidence_json(&prepared.evidence),
        "approximate": prepared.tap == Tap::Simulation,
        "warnings": warnings_json(prepared.tap),
    });
    if let Some(full_range) = prepared.range {
        value["range"] = json!(range_name(full_range));
    }
    if prepared.tap == Tap::Source
        && let Some(need) = prepared.needs.first()
    {
        value["sourceUs"] = json!(need.source_us);
        if analysis.signal != Signal::Sdr {
            value["location"] = json!(need.location);
        }
    }
    value
}

fn warnings_json(tap: Tap) -> Value {
    Value::Array(
        warnings(tap)
            .iter()
            .map(|warning: &Warning| json!(warning.name()))
            .collect(),
    )
}

fn range_name(full_range: bool) -> &'static str {
    if full_range { "full" } else { "limited" }
}

fn markers_json(signal: Signal) -> Value {
    Value::Array(markers(signal).into_iter().map(marker_json).collect())
}

fn marker_json(placed: Placed) -> Value {
    let mut entry = json!({
        "kind": placed.marker.name(),
        "value": placed.marker.value(),
        "code": placed.code,
    });
    if let Some(nits) = placed.nits {
        entry["nits"] = json!(nits.round() as i64);
        entry["nitsCode"] = json!(placed.nits_code());
    }
    entry
}

fn targets_json(signal: Signal) -> Value {
    Value::Array(
        chroma_targets(signal)
            .into_iter()
            .map(target_json)
            .collect(),
    )
}

fn target_json(target: Target) -> Value {
    json!({ "name": target.name, "cb": target.cb, "cr": target.cr })
}

fn evidence_json(evidence: &Evidence) -> Value {
    json!({
        "sequenceId": evidence.sequence_id,
        "sequenceRevision": evidence.sequence_revision,
        "timeUs": evidence.time_us,
        "frameIndex": evidence.frame_index,
        "timebase": { "num": evidence.timebase.0, "den": evidence.timebase.1 },
        "sourceIds": evidence.source_ids,
        "planHash": format!("{:016x}", evidence.plan_hash),
        "stages": evidence.stages,
        "resolution": "preview",
        "cadence": evidence.cadence.name(),
        "signal": evidence.signal.map(Signal::name),
        "gamut": evidence.signal.map(Signal::gamut),
        "precision": evidence.precision.map(Depth::bits),
        "sampledExtent": {
            "width": evidence.sampled_extent.0,
            "height": evidence.sampled_extent.1,
        },
        "faultStatus": evidence.fault.name(),
    })
}
