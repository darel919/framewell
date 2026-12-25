use crate::model::{Project, Us};
use crate::playback::{fallback, timeline};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    FallbackCovers {
        project: Box<Project>,
        window_start_us: Us,
        window_end_us: Us,
    },
    TimelineIndex {
        timeline: timeline::Timeline,
        time_us: Us,
    },
    TimelineOffsetMs {
        timeline: timeline::Timeline,
        index: usize,
        time_us: Us,
    },
    TimelineProjectUs {
        timeline: timeline::Timeline,
        index: usize,
        position_ms: i64,
    },
    StillDurationMs {
        duration_us: Us,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::FallbackCovers {
            project,
            window_start_us,
            window_end_us,
        } => json!(fallback::covers(&project, window_start_us, window_end_us)?),
        Request::TimelineIndex { timeline, time_us } => json!(timeline.index_at(time_us)),
        Request::TimelineOffsetMs {
            timeline,
            index,
            time_us,
        } => json!(timeline.offset_ms(index, time_us)?),
        Request::TimelineProjectUs {
            timeline,
            index,
            position_ms,
        } => json!(timeline.project_us(index, position_ms)?),
        Request::StillDurationMs { duration_us } => {
            json!(timeline::still_duration_ms(duration_us))
        }
    })
}
