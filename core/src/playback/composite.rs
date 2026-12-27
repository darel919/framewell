use crate::model::{Project, Us};
use crate::playback::fallback::{Cover, covers, tail_us};
use crate::reference::timeline::segment::Segment;
use crate::reference::timeline::segmenter::track_segments;

pub fn composite_segments(
    project: &Project,
    track_id: &str,
    window_start_us: Us,
    window_end_us: Us,
    with_tail: bool,
) -> Result<Vec<Segment>, String> {
    let end_us = window_end_us + tail_us(project, with_tail);
    let track = crate::reference::timeline::selection::find_track(project, track_id)?;
    if track.kind == crate::model::TrackKind::Video
        && crate::render::hdr_display::window_clips(track, Some((window_start_us, end_us)))
            .iter()
            .any(|clip| clip.reversed)
    {
        return Err("This playback route cannot render reverse video.".to_owned());
    }
    let black = uncovered(&covers(project, window_start_us, end_us)?);
    let segments = track_segments(project, track_id, window_start_us, end_us)?;
    Ok(segments
        .into_iter()
        .flat_map(|segment| split(segment, &black))
        .collect())
}

fn uncovered(layers: &[Cover]) -> Vec<(Us, Us)> {
    layers
        .iter()
        .filter_map(|cover| match cover.segment {
            Segment::Gap {
                start_us,
                end_us,
                black: true,
            } => Some((start_us, end_us)),
            _ => None,
        })
        .collect()
}

fn split(segment: Segment, black: &[(Us, Us)]) -> Vec<Segment> {
    match segment {
        Segment::Gap {
            start_us, end_us, ..
        } => split_gap(start_us, end_us, black),
        _ => vec![segment],
    }
}

fn split_gap(start_us: Us, end_us: Us, black: &[(Us, Us)]) -> Vec<Segment> {
    let mut pieces = Vec::new();
    let mut cursor = start_us;
    for &(from_us, to_us) in black {
        let (from_us, to_us) = (from_us.max(start_us), to_us.min(end_us));
        if to_us <= from_us {
            continue;
        }
        push_gap(&mut pieces, cursor, from_us, false);
        push_gap(&mut pieces, from_us, to_us, true);
        cursor = to_us;
    }
    push_gap(&mut pieces, cursor, end_us, false);
    pieces
}

fn push_gap(pieces: &mut Vec<Segment>, start_us: Us, end_us: Us, black: bool) {
    if end_us > start_us {
        pieces.push(Segment::Gap {
            start_us,
            end_us,
            black,
        });
    }
}
