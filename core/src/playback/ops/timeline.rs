use crate::model::{Project, Us};
use crate::playback::{composite, dissolve, fallback, timeline};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    FallbackCovers {
        project: Box<Project>,
        window_start_us: Us,
        window_end_us: Us,
        #[serde(default)]
        with_tail: bool,
    },
    CompositeSegments {
        project: Box<Project>,
        track_id: String,
        window_start_us: Us,
        window_end_us: Us,
        #[serde(default)]
        with_tail: bool,
    },
    DissolveTail {
        project: Box<Project>,
        track_id: String,
        window_start_us: Us,
        window_end_us: Us,
        #[serde(default)]
        with_tail: bool,
        #[serde(default)]
        use_proxies: bool,
        #[serde(default)]
        exporting: bool,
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
            with_tail,
        } => json!(fallback::playback_covers(
            &project,
            window_start_us,
            window_end_us,
            with_tail,
        )?),
        Request::CompositeSegments {
            project,
            track_id,
            window_start_us,
            window_end_us,
            with_tail,
        } => json!(composite::composite_segments(
            &project,
            &track_id,
            window_start_us,
            window_end_us,
            with_tail,
        )?),
        Request::DissolveTail {
            project,
            track_id,
            window_start_us,
            window_end_us,
            with_tail,
            use_proxies,
            exporting,
        } => json!(dissolve::tail_pieces(
            &project,
            &track_id,
            (window_start_us, window_end_us),
            with_tail,
            use_proxies,
            exporting,
        )?),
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
