use crate::model::{Clip, ClipKind, Media, Project, Track, Us};
use crate::reference::timeline::dissolve::{dissolve_end_us, outgoing_of};
use crate::reference::timeline::segment::Segment;
use crate::reference::timeline::segmenter::track_segments;
use crate::reference::timeline::selection::media_of;
use crate::reference::timeline::source::source_time;
use crate::retime::{TimedBlend, source_blend};

pub enum Cover<'a> {
    Adjustment(&'a Clip),
    Generator(&'a Clip, crate::model::Generator),
    Picture {
        clip: &'a Clip,
        media: &'a Media,
        source_us: Us,
        blend: Option<TimedBlend>,
    },
}

pub fn text_at(track: &Track, time_us: Us) -> impl Iterator<Item = &Clip> {
    track.clips.iter().filter(move |clip| {
        matches!(clip.kind, ClipKind::Title | ClipKind::Caption) && spans(clip, time_us)
    })
}

pub fn covers_at<'a>(
    project: &'a Project,
    track: &'a Track,
    time_us: Us,
) -> Result<Vec<Cover<'a>>, String> {
    let Some(cover) = cover_at(project, track, time_us)? else {
        return Ok(Vec::new());
    };
    let tail = match &cover {
        Cover::Picture { clip, .. } | Cover::Generator(clip, _) => {
            dissolve_tail(project, track, clip, time_us)
        }
        Cover::Adjustment(_) => None,
    };
    Ok(tail.into_iter().chain([cover]).collect())
}

fn dissolve_tail<'a>(
    project: &'a Project,
    track: &'a Track,
    incoming: &Clip,
    time_us: Us,
) -> Option<Cover<'a>> {
    if time_us >= dissolve_end_us(incoming)? {
        return None;
    }
    let outgoing = &track.clips[outgoing_of(track, incoming)?];
    if let Some(pattern) = outgoing.generator {
        return Some(Cover::Generator(outgoing, pattern));
    }
    let media = media_of(project, outgoing)?;
    let limit = crate::playback::dissolve::tail_limit(outgoing, media);
    let mapped = source_time(outgoing, time_us);
    let source_us = if outgoing.reversed {
        mapped.max(limit)
    } else {
        mapped.min(limit)
    };
    Some(Cover::Picture {
        clip: outgoing,
        media,
        source_us,
        blend: source_blend(outgoing, media, source_us),
    })
}

fn cover_at<'a>(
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
        Segment::Generator { clip_index, .. } => {
            let clip = &track.clips[clip_index];
            Ok(clip
                .generator
                .map(|pattern| Cover::Generator(clip, pattern)))
        }
        Segment::Title { .. } => Ok(None),
        Segment::Gap { .. } => Ok(None),
    }
}

fn picture<'a>(project: &'a Project, clip: &'a Clip, time_us: Us) -> Option<Cover<'a>> {
    let media = media_of(project, clip)?;
    let source_us = source_time(clip, time_us);
    Some(Cover::Picture {
        clip,
        media,
        source_us,
        blend: source_blend(clip, media, source_us),
    })
}

fn spans(clip: &Clip, time_us: Us) -> bool {
    clip.enabled && (clip.start_us..clip.end_us()).contains(&time_us)
}
