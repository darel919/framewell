use super::view;
use crate::edit::TimelineEdit;
use crate::model::{Clip, Marker, Us};
use serde::Deserialize;
use serde_json::{Value, json};

const BEAT_MARKER_COLOR: u32 = 0xFFA855F7;
const MIN_BEAT_SPEED: f64 = 0.01;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    BeatMarkers {
        clip: Box<Clip>,
        beats_us: Vec<Us>,
        names: Vec<String>,
    },
}

pub fn run(request: Request) -> Value {
    match request {
        Request::BeatMarkers {
            clip,
            beats_us,
            names,
        } => json!(beat_markers(&clip, &beats_us, &names)),
    }
}

fn beat_markers(clip: &Clip, beats_us: &[Us], names: &[String]) -> Vec<TimelineEdit> {
    let speed = f64::from(clip.speed).max(MIN_BEAT_SPEED);
    let markers: Vec<Marker> = beats_us
        .iter()
        .zip(names)
        .filter_map(|(beat_us, name)| {
            let time_us = clip.start_us + (*beat_us as f64 / speed) as Us;
            view::covers(clip, time_us).then(|| Marker {
                time_us,
                name: name.clone(),
                color_argb: BEAT_MARKER_COLOR,
                ..Marker::default()
            })
        })
        .collect();
    if markers.is_empty() {
        Vec::new()
    } else {
        vec![TimelineEdit::AddMarkers { markers }]
    }
}
