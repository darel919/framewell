use super::EditError;
use crate::model::{
    Clip, ClipKind, ConformMode, GradeMask, Media, MediaKind, Project, Sequence, Track, TrackKind,
    Us,
};
use crate::retime::{SpeedCurve, source_span};

pub const MIN_SPEED: f32 = 0.1;
pub const MAX_SPEED: f32 = 10.0;
const MIN_MASK_SIZE: f32 = 0.01;
pub const INTERPRET_NEEDS_MEDIA: &str = "only media clips can interpret at the sequence rate";
pub const INTERPRET_NEEDS_RATE: &str = "this media has no known frame rate to interpret";

pub fn fit_fades(clip: &mut Clip) {
    let longest = clip.duration_us.max(0);
    clip.fade_in_us = clip.fade_in_us.clamp(0, longest);
    clip.fade_out_us = clip.fade_out_us.clamp(0, longest);
    let transitions = [&mut clip.transition_in, &mut clip.transition_out];
    for transition in transitions.into_iter().flatten() {
        transition.duration_us = transition.duration_us.clamp(0, longest);
    }
}

pub fn not_found(entity: &'static str, id: &str) -> EditError {
    EditError::NotFound {
        entity,
        id: id.to_owned(),
    }
}

pub fn position_of<T>(
    items: &[T],
    entity: &'static str,
    id: &str,
    id_of: impl Fn(&T) -> &str,
) -> Result<usize, EditError> {
    items
        .iter()
        .position(|item| id_of(item) == id)
        .ok_or_else(|| not_found(entity, id))
}

pub fn locate_clip(sequence: &Sequence, clip_id: &str) -> Result<(usize, usize), EditError> {
    sequence
        .tracks
        .iter()
        .enumerate()
        .find_map(|(track, t)| {
            t.clips
                .iter()
                .position(|c| c.id == clip_id)
                .map(|clip| (track, clip))
        })
        .ok_or_else(|| not_found("clip", clip_id))
}

pub fn clip_taken(sequence: &Sequence, id: &str) -> bool {
    sequence
        .tracks
        .iter()
        .flat_map(|t| &t.clips)
        .any(|c| c.id == id)
}

pub fn resolve_id(
    project: &mut Project,
    requested: String,
    entity: &'static str,
    is_taken: impl Fn(&Project, &str) -> bool,
) -> Result<String, EditError> {
    if requested.is_empty() {
        return Ok(fresh_id(project, entity, is_taken));
    }
    if is_taken(project, &requested) {
        return Err(EditError::DuplicateId {
            entity,
            id: requested,
        });
    }
    Ok(requested)
}

pub fn fresh_id(
    project: &mut Project,
    entity: &str,
    is_taken: impl Fn(&Project, &str) -> bool,
) -> String {
    loop {
        let id = project.alloc_id(entity);
        if !is_taken(project, &id) {
            return id;
        }
    }
}

pub fn ensure_unlocked(track: &Track) -> Result<(), EditError> {
    if track.locked {
        return Err(EditError::TrackLocked {
            track_id: track.id.clone(),
        });
    }
    Ok(())
}

pub fn ensure_speed(speed: f32) -> Result<(), EditError> {
    if (MIN_SPEED..=MAX_SPEED).contains(&speed) {
        return Ok(());
    }
    Err(EditError::Invalid("speed must be between 0.1 and 10"))
}

fn ensure_speed_keys(clip: &Clip) -> Result<(), EditError> {
    if clip.speed_keys.is_empty() {
        return Ok(());
    }
    for key in &clip.speed_keys {
        if !(0..=clip.duration_us).contains(&key.time_us) {
            return Err(EditError::Invalid("speed keys must be inside the clip"));
        }
        ensure_speed(key.value)?;
    }
    SpeedCurve::new(clip.speed_keys.clone(), clip.speed)
        .map(drop)
        .map_err(|_| EditError::Invalid("speed keys must be in increasing time order"))
}

fn ensure_grade_mask(mask: &GradeMask) -> Result<(), EditError> {
    let within_unit = |value: f32| (0.0..=1.0).contains(&value);
    if !(within_unit(mask.center_x) && within_unit(mask.center_y) && within_unit(mask.feather)) {
        return Err(EditError::Invalid(
            "mask centre and feather must be between 0 and 1",
        ));
    }
    let within_size = |value: f32| (MIN_MASK_SIZE..=1.0).contains(&value);
    if !(within_size(mask.width) && within_size(mask.height)) {
        return Err(EditError::Invalid(
            "mask width and height must be between 0.01 and 1",
        ));
    }
    if !(-180.0..=180.0).contains(&mask.rotation) {
        return Err(EditError::Invalid(
            "mask rotation must be between -180 and 180 degrees",
        ));
    }
    Ok(())
}

pub fn ensure_clear(track: &Track, index: usize) -> Result<(), EditError> {
    let clip = &track.clips[index];
    let clashes = track.clips.iter().enumerate().any(|(other, c)| {
        other != index && c.start_us < clip.end_us() && clip.start_us < c.end_us()
    });
    if clashes {
        return Err(EditError::Overlap {
            track_id: track.id.clone(),
            clip_id: clip.id.clone(),
        });
    }
    Ok(())
}

pub fn shift_clips_from(track: &mut Track, from: Us, delta: Us) {
    for clip in track.clips.iter_mut().filter(|c| c.start_us >= from) {
        clip.start_us += delta;
    }
}

pub fn validate_clip(media: &[Media], track: &Track, clip: &Clip) -> Result<(), EditError> {
    if clip.duration_us <= 0 {
        return Err(EditError::Invalid("clip duration must be positive"));
    }
    if clip.start_us < 0 {
        return Err(EditError::Invalid("clip start must not be negative"));
    }
    if clip.source_in_us < 0 {
        return Err(EditError::Invalid("clip source-in must not be negative"));
    }
    ensure_speed(clip.speed)?;
    ensure_speed_keys(clip)?;
    ensure_conform_kind(clip)?;
    if clip.reversed && clip.kind != ClipKind::Media {
        return Err(EditError::Invalid("Reverse needs a video or audio clip."));
    }
    if let Some(mask) = &clip.mask {
        ensure_grade_mask(mask)?;
    }
    if clip.generator.is_some() && clip.kind != ClipKind::Generator {
        return Err(EditError::Invalid("only generator clips carry a generator"));
    }
    match clip.kind {
        ClipKind::Media => validate_media_clip(media, track, clip),
        ClipKind::Title | ClipKind::Adjustment | ClipKind::Caption => {
            validate_visual_clip(track, clip)
        }
        ClipKind::Generator => validate_generator_clip(track, clip),
    }
}

fn validate_media_clip(media: &[Media], track: &Track, clip: &Clip) -> Result<(), EditError> {
    let media_id = clip
        .media_id
        .as_deref()
        .ok_or(EditError::Invalid("media clip needs a media reference"))?;
    let item = media
        .iter()
        .find(|m| m.id == media_id)
        .ok_or_else(|| not_found("media", media_id))?;
    if clip.reversed && !crate::retime::can_reverse(clip, Some(item)) {
        return Err(EditError::Invalid("Reverse needs a video or audio clip."));
    }
    ensure_interpretable(clip, item)?;
    check_media_fit(track, clip, item)
}

fn ensure_conform_kind(clip: &Clip) -> Result<(), EditError> {
    if clip.conform_mode == ConformMode::InterpretAtSequenceRate && clip.kind != ClipKind::Media {
        return Err(EditError::Invalid(INTERPRET_NEEDS_MEDIA));
    }
    Ok(())
}

fn ensure_interpretable(clip: &Clip, media: &Media) -> Result<(), EditError> {
    if clip.conform_mode == ConformMode::InterpretAtSequenceRate && media.frame_rate.is_none() {
        return Err(EditError::Invalid(INTERPRET_NEEDS_RATE));
    }
    Ok(())
}

fn validate_visual_clip(track: &Track, clip: &Clip) -> Result<(), EditError> {
    ensure_no_media(clip)?;
    ensure_video_track(
        track,
        "title, adjustment and caption clips need a video track",
    )
}

fn validate_generator_clip(track: &Track, clip: &Clip) -> Result<(), EditError> {
    ensure_no_media(clip)?;
    if clip.generator.is_none() {
        return Err(EditError::Invalid("generator clips need a generator"));
    }
    ensure_video_track(track, "generator clips need a video track")
}

fn ensure_no_media(clip: &Clip) -> Result<(), EditError> {
    if clip.media_id.is_some() {
        return Err(EditError::Invalid("only media clips reference media"));
    }
    Ok(())
}

fn ensure_video_track(track: &Track, reason: &'static str) -> Result<(), EditError> {
    if track.kind != TrackKind::Video {
        return Err(EditError::Invalid(reason));
    }
    Ok(())
}

pub fn check_media_fit(track: &Track, clip: &Clip, media: &Media) -> Result<(), EditError> {
    match (media.kind, track.kind) {
        (MediaKind::Audio, TrackKind::Video) => {
            return Err(EditError::Invalid("audio media needs an audio track"));
        }
        (MediaKind::Video, TrackKind::Audio) if !media.has_audio => {
            return Err(EditError::Invalid("this video has no sound"));
        }
        (MediaKind::Image, TrackKind::Audio) => {
            return Err(EditError::Invalid("images need a video track"));
        }
        _ => {}
    }
    let bounded = media.kind != MediaKind::Image;
    if bounded
        && clip
            .source_in_us
            .saturating_add(source_span(clip, clip.duration_us))
            > media.duration_us
    {
        return Err(EditError::SourceOutOfRange {
            clip_id: clip.id.clone(),
        });
    }
    Ok(())
}

pub fn ensure_frame_format(
    fps_num: u32,
    fps_den: u32,
    width: u32,
    height: u32,
) -> Result<(), EditError> {
    if fps_num == 0 || fps_den == 0 {
        return Err(EditError::Invalid("frame rate must be positive"));
    }
    if width == 0 || height == 0 {
        return Err(EditError::Invalid("frame size must be positive"));
    }
    Ok(())
}
