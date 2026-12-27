use super::classify::classify;
use super::segment::Segment;
use super::selection::{find_track, media_of};
use crate::model::{Project, Us};

pub fn track_segments(
    project: &Project,
    track_id: &str,
    window_start_us: Us,
    window_end_us: Us,
) -> Result<Vec<Segment>, String> {
    let track = find_track(project, track_id)?;
    let mut order: Vec<usize> = (0..track.clips.len())
        .filter(|&index| track.clips[index].enabled)
        .collect();
    order.sort_by_key(|&index| track.clips[index].start_us);
    let mut segments = Vec::new();
    let mut cursor = window_start_us;
    for index in order {
        let clip = &track.clips[index];
        let start = clip.start_us.max(cursor);
        let end = clip.end_us().min(window_end_us);
        if end <= start {
            continue;
        }
        push_gap(&mut segments, cursor, start);
        let media = media_of(project, clip);
        segments.push(classify(track.kind, index, clip, media, start, end));
        cursor = end;
    }
    push_gap(&mut segments, cursor, window_end_us);
    Ok(segments)
}

fn push_gap(segments: &mut Vec<Segment>, from_us: Us, to_us: Us) {
    if to_us > from_us {
        segments.push(Segment::Gap {
            start_us: from_us,
            end_us: to_us,
            black: false,
        });
    }
}
