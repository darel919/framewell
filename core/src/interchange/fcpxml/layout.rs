use crate::model::{Clip, TrackKind};

use super::super::timeline::{ClipView, Source, Timeline, TrackView};

#[derive(Debug, Clone, Copy)]
pub struct MediaClip<'a> {
    pub clip: &'a Clip,
    pub source: Source<'a>,
    pub name: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub struct Connected<'a> {
    pub lane: i64,
    pub item: MediaClip<'a>,
}

pub struct Slot<'a> {
    pub start_us: i64,
    pub end_us: i64,
    pub item: Option<MediaClip<'a>>,
    pub connected: Vec<Connected<'a>>,
}

pub fn build<'a>(timeline: &Timeline<'a>) -> Vec<Slot<'a>> {
    let (spine, connected) = split(timeline);
    let mut slots = spine_slots(spine, timeline.sequence.duration_us());
    for overlay in connected {
        attach(&mut slots, overlay);
    }
    slots
}

impl<'a> MediaClip<'a> {
    fn from_view(view: ClipView<'a>) -> Option<Self> {
        Some(Self {
            clip: view.clip,
            source: view.source?,
            name: view.name(),
        })
    }
}

impl<'a> Slot<'a> {
    fn gap(start_us: i64, end_us: i64) -> Self {
        Self {
            start_us,
            end_us,
            item: None,
            connected: Vec::new(),
        }
    }

    fn clip(item: MediaClip<'a>) -> Self {
        Self {
            start_us: item.clip.start_us,
            end_us: item.clip.end_us(),
            item: Some(item),
            connected: Vec::new(),
        }
    }
}

fn split<'a>(timeline: &Timeline<'a>) -> (Vec<MediaClip<'a>>, Vec<Connected<'a>>) {
    let primary = timeline
        .tracks
        .iter()
        .position(|view| view.track.kind == TrackKind::Video);
    let mut spine = Vec::new();
    let mut connected = Vec::new();
    let mut video_lane = 0;
    let mut audio_lane = 0;
    for (index, view) in timeline.tracks.iter().enumerate() {
        if Some(index) == primary {
            spine.extend(view.clips.iter().copied().filter_map(MediaClip::from_view));
        } else if view.track.kind == TrackKind::Video {
            video_lane += 1;
            push_lane(&mut connected, view, video_lane);
        } else {
            audio_lane -= 1;
            push_lane(&mut connected, view, audio_lane);
        }
    }
    (spine, connected)
}

fn push_lane<'a>(connected: &mut Vec<Connected<'a>>, view: &TrackView<'a>, lane: i64) {
    connected.extend(
        view.clips
            .iter()
            .copied()
            .filter_map(MediaClip::from_view)
            .map(|item| Connected { lane, item }),
    );
}

fn spine_slots(items: Vec<MediaClip<'_>>, total_us: i64) -> Vec<Slot<'_>> {
    let mut slots = Vec::new();
    let mut cursor = 0;
    for item in items {
        let start = item.clip.start_us;
        if start > cursor {
            slots.push(Slot::gap(cursor, start));
        }
        cursor = cursor.max(item.clip.end_us());
        slots.push(Slot::clip(item));
    }
    if total_us > cursor {
        slots.push(Slot::gap(cursor, total_us));
    }
    slots
}

fn attach<'a>(slots: &mut [Slot<'a>], overlay: Connected<'a>) {
    let start = overlay.item.clip.start_us;
    let index = slots
        .iter()
        .rposition(|slot| slot.start_us <= start)
        .unwrap_or(0);
    if let Some(slot) = slots.get_mut(index) {
        slot.connected.push(overlay);
    }
}
