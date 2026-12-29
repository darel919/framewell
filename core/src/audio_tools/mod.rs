pub mod cut_plan;
pub mod envelope;
pub mod native;
pub mod range;
pub mod sampling;
pub mod silence;
pub mod sync_by_sound;

use crate::model::{Clip, Marker, Us};
use cut_plan::{CutFollower, CutTarget, plan_silence_cuts};
use range::TimeRange;
use sampling::{envelope_span, source_peak_range};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    SourcePeakRange {
        clip: Box<Clip>,
        peak_hop_us: Us,
    },
    EnvelopeSpan {
        clip: Box<Clip>,
        peaks_origin_us: Us,
        peak_hop_us: Us,
        peak_count: usize,
    },
    PlanSilenceCuts {
        targets: Vec<CutTarget>,
        ranges: Vec<TimeRange>,
        #[serde(default)]
        followers: Vec<CutFollower>,
        #[serde(default)]
        markers: Vec<Marker>,
    },
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|error| error.to_string())?;
    Ok(match request {
        Request::SourcePeakRange { clip, peak_hop_us } => {
            json!(source_peak_range(&clip, peak_hop_us))
        }
        Request::EnvelopeSpan {
            clip,
            peaks_origin_us,
            peak_hop_us,
            peak_count,
        } => json!(envelope_span(
            &clip,
            peaks_origin_us,
            peak_hop_us,
            peak_count
        )),
        Request::PlanSilenceCuts {
            targets,
            ranges,
            followers,
            markers,
        } => json!(plan_silence_cuts(&targets, &ranges, &followers, &markers)),
    })
}
