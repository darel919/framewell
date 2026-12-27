use super::MIN_CLIP_US;
use crate::interaction::view::{clip, track_of};
use crate::model::{Clip, Media, MediaKind, Track, Us};
use crate::retime::{source_span, speed_at};

pub struct SlideSpan {
    pub group: Vec<String>,
    pub left: Vec<String>,
    pub right: Vec<String>,
    min_delta: Us,
    max_delta: Us,
}

#[derive(Clone, Copy)]
struct Bounds {
    low: Us,
    high: Us,
}

impl Bounds {
    const FREE: Self = Self {
        low: Us::MIN,
        high: Us::MAX,
    };

    fn intersect(self, other: Option<Self>) -> Self {
        match other {
            None => self,
            Some(other) => Self {
                low: self.low.max(other.low),
                high: self.high.min(other.high),
            },
        }
    }
}

impl SlideSpan {
    pub fn of(tracks: &[Track], media: &[Media], clip_id: &str) -> Self {
        let group = slide_group(tracks, clip_id);
        let (left, right) = neighbour_ids(tracks, &group);
        let bounds = group.iter().fold(Bounds::FREE, |acc, id| {
            acc.intersect(Some(clip_bounds(tracks, media, id)))
        });
        Self {
            group,
            left,
            right,
            min_delta: bounds.low,
            max_delta: bounds.high,
        }
    }

    pub fn clamp(&self, delta_us: Us) -> Us {
        delta_us.clamp(self.min_delta, self.max_delta.max(self.min_delta))
    }
}

fn slide_group(tracks: &[Track], clip_id: &str) -> Vec<String> {
    let Some(link) = clip(tracks, clip_id).and_then(|clip| clip.link_id.clone()) else {
        return vec![clip_id.to_string()];
    };
    tracks
        .iter()
        .flat_map(|track| &track.clips)
        .filter(|candidate| {
            candidate.id == clip_id || candidate.link_id.as_deref() == Some(link.as_str())
        })
        .map(|candidate| candidate.id.clone())
        .collect()
}

fn neighbour_ids(tracks: &[Track], group: &[String]) -> (Vec<String>, Vec<String>) {
    let mut left: Vec<String> = Vec::new();
    let mut right: Vec<String> = Vec::new();
    for track in tracks {
        for (index, clip) in track.clips.iter().enumerate() {
            if !group.contains(&clip.id) {
                continue;
            }
            let before = index.checked_sub(1).map(|previous| &track.clips[previous]);
            if let Some(before) = before.filter(|before| before.end_us() == clip.start_us) {
                push_unique(&mut left, &before.id);
            }
            let after = track.clips.get(index + 1);
            if let Some(after) = after.filter(|after| after.start_us == clip.end_us()) {
                push_unique(&mut right, &after.id);
            }
        }
    }
    (left, right)
}

fn push_unique(ids: &mut Vec<String>, id: &str) {
    if !ids.iter().any(|existing| existing == id) {
        ids.push(id.to_string());
    }
}

fn clip_bounds(tracks: &[Track], media: &[Media], clip_id: &str) -> Bounds {
    let Some(track) = track_of(tracks, clip_id) else {
        return Bounds { low: 0, high: 0 };
    };
    let Some(index) = track.clips.iter().position(|clip| clip.id == clip_id) else {
        return Bounds { low: 0, high: 0 };
    };
    let current = &track.clips[index];
    let before = index
        .checked_sub(1)
        .map(|previous| left_bounds(media, current, &track.clips[previous]));
    let after = track
        .clips
        .get(index + 1)
        .map(|next| right_bounds(media, current, next));
    Bounds {
        low: -current.start_us,
        high: Us::MAX,
    }
    .intersect(before)
    .intersect(after)
}

fn left_bounds(media: &[Media], clip: &Clip, left: &Clip) -> Bounds {
    if left.end_us() != clip.start_us {
        return Bounds {
            low: left.end_us() - clip.start_us,
            high: Us::MAX,
        };
    }
    Bounds {
        low: MIN_CLIP_US - left.duration_us,
        high: extension_limit(media, left),
    }
}

fn right_bounds(media: &[Media], clip: &Clip, right: &Clip) -> Bounds {
    if right.start_us != clip.end_us() {
        return Bounds {
            low: Us::MIN,
            high: right.start_us - clip.end_us(),
        };
    }
    Bounds {
        low: if right.reversed {
            -reverse_head_limit(media, right)
        } else {
            -source_time(right)
        },
        high: right.duration_us - MIN_CLIP_US,
    }
}

fn source_time(clip: &Clip) -> Us {
    (clip.source_in_us as f32 / clip.speed) as Us
}

fn extension_limit(media: &[Media], clip: &Clip) -> Us {
    if clip.reversed {
        return (clip.source_in_us as f64 / f64::from(speed_at(clip, clip.duration_us))) as Us;
    }
    match bounded_media(media, clip) {
        Some(item) => {
            let source_left = item.duration_us - clip.source_in_us;
            (source_left as f32 / clip.speed) as Us - clip.duration_us
        }
        None => Us::MAX,
    }
}

fn reverse_head_limit(media: &[Media], clip: &Clip) -> Us {
    let Some(item) = bounded_media(media, clip) else {
        return Us::MAX;
    };
    let used = clip
        .source_in_us
        .saturating_add(source_span(clip, clip.duration_us));
    let available = item.duration_us.saturating_sub(used).max(0);
    (available as f64 / f64::from(speed_at(clip, 0))) as Us
}

fn bounded_media<'a>(media: &'a [Media], clip: &Clip) -> Option<&'a Media> {
    clip.media_id
        .as_deref()
        .and_then(|id| media.iter().find(|item| item.id == id))
        .filter(|item| item.kind != MediaKind::Image)
}
