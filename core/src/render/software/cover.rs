use crate::model::{Clip, ClipKind, Media, Project, Track, Us};
use crate::reference::timeline::segment::Segment;
use crate::reference::timeline::segmenter::track_segments;
use crate::reference::timeline::selection::media_of;
use crate::reference::timeline::source::source_time;

pub enum Cover<'a> {
    Adjustment(&'a Clip),
    Picture {
        clip: &'a Clip,
        media: &'a Media,
        source_us: Us,
    },
}

pub fn cover_at<'a>(
    project: &'a Project,
    track: &'a Track,
    time_us: Us,
) -> Result<Option<Cover<'a>>, String> {
    if let Some(clip) = track
        .clips
        .iter()
        .find(|clip| clip.kind == ClipKind::Adjustment && spans(clip, time_us))
    {
        return Ok(Some(Cover::Adjustment(clip)));
    }
    picture_cover(project, track, time_us)
}

fn picture_cover<'a>(
    project: &'a Project,
    track: &'a Track,
    time_us: Us,
) -> Result<Option<Cover<'a>>, String> {
    let segments = track_segments(project, &track.id, time_us, time_us + 1)?;
    let Some(segment) = segments
        .into_iter()
        .find(|segment| !matches!(segment, Segment::Gap { .. }))
    else {
        return Ok(None);
    };
    match segment {
        Segment::Clip { clip_index, .. } => Ok(picture(project, &track.clips[clip_index], time_us)),
        Segment::Title { clip_index, .. } | Segment::Generator { clip_index, .. } => Err(format!(
            "clip {} is a title or generator, which the software frame cannot draw yet",
            track.clips[clip_index].id
        )),
        Segment::Gap { .. } => Ok(None),
    }
}

fn picture<'a>(project: &'a Project, clip: &'a Clip, time_us: Us) -> Option<Cover<'a>> {
    let media = media_of(project, clip)?;
    Some(Cover::Picture {
        clip,
        media,
        source_us: source_time(clip, time_us),
    })
}

fn spans(clip: &Clip, time_us: Us) -> bool {
    (clip.start_us..clip.end_us()).contains(&time_us)
}
