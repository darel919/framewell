use serde_json::{Value, json};

use crate::model::{Project, Rate, Sequence, TrackKind};

use super::timeline::{ClipView, Timeline, TrackView, mean_speed};

pub fn to_otio(project: &Project, sequence: &Sequence) -> String {
    let timeline = Timeline::new(project, sequence);
    let tracks: Vec<Value> = timeline
        .tracks
        .iter()
        .map(|view| track(view, timeline.rate))
        .collect();
    json!({
        "OTIO_SCHEMA": "Timeline.1",
        "name": project.name,
        "metadata": {},
        "global_start_time": null,
        "tracks": {
            "OTIO_SCHEMA": "Stack.1",
            "name": "tracks",
            "metadata": {},
            "source_range": null,
            "effects": [],
            "markers": [],
            "children": tracks,
        },
    })
    .to_string()
}

fn track(view: &TrackView<'_>, rate: Rate) -> Value {
    let mut children = Vec::new();
    let mut cursor = 0;
    for clip in &view.clips {
        let start = clip.clip.start_us;
        if start > cursor {
            children.push(gap(rate, cursor, start));
        }
        children.push(clip_item(rate, *clip));
        cursor = cursor.max(clip.clip.end_us());
    }
    json!({
        "OTIO_SCHEMA": "Track.1",
        "name": view.track.name,
        "metadata": {},
        "kind": kind_name(view.track.kind),
        "source_range": null,
        "effects": [],
        "markers": [],
        "children": children,
    })
}

fn gap(rate: Rate, from_us: i64, to_us: i64) -> Value {
    let duration = rate.frames(to_us) - rate.frames(from_us);
    json!({
        "OTIO_SCHEMA": "Gap.1",
        "name": "",
        "metadata": {},
        "source_range": time_range(rate, 0, duration),
        "effects": [],
        "markers": [],
    })
}

fn clip_item(rate: Rate, view: ClipView<'_>) -> Value {
    let clip = view.clip;
    let duration = rate.frames(clip.end_us()) - rate.frames(clip.start_us);
    json!({
        "OTIO_SCHEMA": "Clip.1",
        "name": view.name(),
        "metadata": {},
        "source_range": time_range(rate, rate.frames(clip.source_in_us), duration),
        "effects": effects(mean_speed(clip)),
        "markers": [],
        "media_reference": media_reference(view),
    })
}

fn effects(speed: f32) -> Value {
    if speed == 1.0 {
        return json!([]);
    }
    json!([{
        "OTIO_SCHEMA": "LinearTimeWarp.1",
        "name": "",
        "metadata": {},
        "effect_name": "",
        "time_scalar": f64::from(speed),
    }])
}

fn media_reference(view: ClipView<'_>) -> Value {
    match view.source {
        Some(source) => json!({
            "OTIO_SCHEMA": "ExternalReference.1",
            "name": source.media.name,
            "metadata": {},
            "available_range": null,
            "available_image_bounds": null,
            "target_url": source.media.uri,
        }),
        None => json!({
            "OTIO_SCHEMA": "MissingReference.1",
            "name": "",
            "metadata": {},
            "available_range": null,
            "available_image_bounds": null,
        }),
    }
}

fn time_range(rate: Rate, start_frames: i64, duration_frames: i64) -> Value {
    json!({
        "OTIO_SCHEMA": "TimeRange.1",
        "start_time": rational(rate, start_frames),
        "duration": rational(rate, duration_frames),
    })
}

fn rational(rate: Rate, frames: i64) -> Value {
    json!({
        "OTIO_SCHEMA": "RationalTime.1",
        "rate": rate.fps(),
        "value": frames,
    })
}

fn kind_name(kind: TrackKind) -> &'static str {
    match kind {
        TrackKind::Video => "Video",
        TrackKind::Audio => "Audio",
    }
}
