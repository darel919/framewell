use super::identity::Identity;
use super::route::{Reason, Route, Subject, Target, Timeline, decide};
use super::signal::{Depth, Signal};
use super::tap::Tap;
use crate::color::hdr::Hdr;
use crate::export::timing::time_us as frame_time_us;
use crate::model::{Clip, ClipKind, Project, Rate, Renderer, Sequence, Us, picture_held_fields};
use crate::playback::held_spans::held_at;
use crate::reference::timeline::source::{clip_signal, clip_source_choice};
use crate::render::cache_identity::{CacheStage, Derivation, derived_key};
use crate::render::frame_evidence::{
    self, FaultStatus, FrameEvidence, FrameFacts, lut_contents, source_ids,
};
use crate::render::hdr_display::{PreviewRange, SequenceMaster, preview_range, sequence_master};
use crate::render::output::active_sequence;
use crate::render::software::plan::{SourceNeed, needs, preview_size};
use std::borrow::Cow;

pub struct Prepared<'a> {
    pub tap: Tap,
    pub project: Cow<'a, Project>,
    pub time_us: Us,
    pub needs: Vec<SourceNeed>,
    pub route: Route,
    pub identity: Identity,
    pub evidence: FrameEvidence,
    pub range: Option<bool>,
    pub size: (usize, usize),
}

const MAX_SCOPE_PIXELS: usize = 1_048_576;

pub fn prepare<'a>(
    project: &'a Project,
    tap: Tap,
    clip_id: Option<&str>,
    time_us: Us,
) -> Result<Prepared<'a>, String> {
    let sequence = active_sequence(project)?;
    let time_us = delivered_time(sequence, time_us);
    let scoped = match clip_id {
        Some(id) if tap.is_clip_scoped() => Cow::Owned(isolate(project, id)),
        _ => Cow::Borrowed(project),
    };
    let size = scope_size(project)?;
    let needs = needs(&scoped, time_us, size)?;
    let target = match tap {
        Tap::Simulation => Target::Simulation(timeline(project)),
        Tap::Program => Target::Program(timeline(project)),
        Tap::Clip => Target::Clip(
            subject(&scoped, clip_id, time_us, &needs),
            timeline(project),
        ),
        Tap::Source => Target::Source(subject(&scoped, clip_id, time_us, &needs)),
    };
    let lut_digest = lut_contents(&scoped)?;
    let plan_hash = frame_evidence::plan_hash(&scoped, &lut_digest)?;
    let contents = format!(
        "{lut_digest}|{}",
        frame_evidence::proxy_contents(&scoped, &needs)
    );
    let range = source_range(&scoped, clip_id, &needs, tap);
    let route = if held_blocks(project, tap, clip_id, time_us) {
        Route::Unavailable(Reason::HeldValue)
    } else {
        let route = decide(target);
        if tap != Tap::Source
            && matches!(route, Route::Analyze(_))
            && crate::render::renderer::for_project(project.renderer, project).renderer
                == Renderer::Vulkan
        {
            Route::Unavailable(Reason::RendererReadbackUnavailable)
        } else {
            route
        }
    };
    let (signal, precision) = match &route {
        Route::Analyze(analysis) => (Some(analysis.signal), Some(analysis.depth)),
        Route::Unavailable(_) => (None, None),
    };
    let precision_name = format!("{precision:?}");
    let derived = sequence_key(sequence, tap, time_us, &precision_name, &contents)?;
    let mut evidence = FrameEvidence::describe(
        &scoped,
        FrameFacts {
            time_us,
            dimensions: size,
            sampled_extent: Some(size),
            plan_hash,
            source_ids: source_ids(&needs),
            proxy_ids: frame_evidence::proxy_ids(&scoped, &needs),
            signal,
            precision: precision.map(Depth::bits),
            fault: FaultStatus::Unmeasured,
        },
    )?;
    evidence.stage = Some(tap.name());
    Ok(Prepared {
        tap,
        time_us,
        route,
        identity: Identity {
            tap,
            sequence_id: sequence.id.clone(),
            revision: sequence.revision,
            time_us,
            clip_id: clip_id.filter(|_| tap.is_clip_scoped()).map(str::to_owned),
            plan_hash,
            derived,
        },
        evidence,
        project: scoped,
        needs,
        range,
        size,
    })
}

fn delivered_time(sequence: &Sequence, time_us: Us) -> Us {
    let rate = Rate::of(sequence);
    frame_time_us(rate, rate.frames(time_us))
}

pub fn scope_size(project: &Project) -> Result<(usize, usize), String> {
    let sequence = active_sequence(project)?;
    let (mut width, mut height) = preview_size(sequence);
    let Some(pixels) = width.checked_mul(height) else {
        return Err("scope preview dimensions overflow".to_owned());
    };
    if pixels > MAX_SCOPE_PIXELS {
        let scale = (MAX_SCOPE_PIXELS as f64 / pixels as f64).sqrt();
        width = ((width as f64 * scale).floor() as usize).max(1);
        height = ((height as f64 * scale).floor() as usize).max(1);
        if width
            .checked_mul(height)
            .is_none_or(|count| count > MAX_SCOPE_PIXELS)
        {
            if width >= height && width > 1 {
                width = (MAX_SCOPE_PIXELS / height.max(1)).max(1);
            } else if height > 1 {
                height = (MAX_SCOPE_PIXELS / width.max(1)).max(1);
            } else {
                return Err("scope preview exceeds its sampling limit".to_owned());
            }
        }
    }
    Ok((width, height))
}

fn source_range(
    project: &Project,
    clip_id: Option<&str>,
    needs: &[SourceNeed],
    tap: Tap,
) -> Option<bool> {
    if tap != Tap::Source {
        return None;
    }
    let media_id = &needs.first()?.media_id;
    let media = project.media.iter().find(|media| &media.id == media_id)?;
    let clip = find_clip(project, clip_id?)?;
    (!clip_source_choice(media, clip, false).is_proxy())
        .then(|| clip_signal(media, clip).full_range)
        .flatten()
}

pub fn signal_of(hdr: Hdr) -> Signal {
    match hdr {
        Hdr::Hlg => Signal::Hlg,
        Hdr::Pq => Signal::Pq,
    }
}

fn isolate(project: &Project, clip_id: &str) -> Project {
    let mut scoped = project.clone();
    let active = scoped.active_sequence_id.clone();
    if let Some(sequence) = scoped
        .sequences
        .iter_mut()
        .find(|sequence| sequence.id == active)
    {
        for track in &mut sequence.tracks {
            track.clips.retain(|clip| clip.id == clip_id);
        }
    }
    scoped
}

pub fn timeline(project: &Project) -> Timeline {
    if crate::render::mastering::managed(project) {
        return match sequence_master(project) {
            SequenceMaster::Sdr => Timeline::Sdr,
            SequenceMaster::Pq => Timeline::Hdr(Signal::Pq),
            SequenceMaster::Hlg => Timeline::Hdr(Signal::Hlg),
            SequenceMaster::Unresolved => Timeline::Unresolved,
        };
    }
    match preview_range(project, false) {
        PreviewRange::Sdr => Timeline::Sdr,
        PreviewRange::Hdr => Timeline::Unresolved,
        PreviewRange::ToneMappedMixed | PreviewRange::ToneMappedSoftware => Timeline::Mixed,
    }
}

fn subject(project: &Project, clip_id: Option<&str>, time_us: Us, needs: &[SourceNeed]) -> Subject {
    let Some(clip) = clip_id.and_then(|id| find_clip(project, id)) else {
        return Subject::MissingClip;
    };
    if !(clip.start_us..clip.end_us()).contains(&time_us) {
        return Subject::OutOfRange;
    }
    match clip.kind {
        ClipKind::Adjustment => Subject::NoPicture,
        ClipKind::Title | ClipKind::Caption | ClipKind::Generator => Subject::Graphic,
        ClipKind::Media => needs.first().map_or(Subject::MissingMedia, |need| {
            Subject::Picture(need.hdr.map(signal_of))
        }),
    }
}

fn held_blocks(project: &Project, tap: Tap, clip_id: Option<&str>, time_us: Us) -> bool {
    match (tap, clip_id) {
        (Tap::Clip | Tap::Source, Some(id)) => find_clip(project, id).is_some_and(|clip| {
            (clip.start_us..clip.end_us()).contains(&time_us)
                && !picture_held_fields(&project.held, clip).is_empty()
        }),
        (Tap::Clip | Tap::Source, None) => false,
        (Tap::Program | Tap::Simulation, _) => held_at(project, time_us),
    }
}

fn find_clip<'p>(project: &'p Project, clip_id: &str) -> Option<&'p Clip> {
    let sequence = active_sequence(project).ok()?;
    sequence
        .tracks
        .iter()
        .flat_map(|track| track.clips.iter())
        .find(|clip| clip.id == clip_id)
}

fn sequence_key(
    sequence: &Sequence,
    tap: Tap,
    time_us: Us,
    precision: &str,
    lut_digest: &str,
) -> Result<Option<String>, String> {
    let stage = match tap {
        Tap::Program => CacheStage::Program,
        Tap::Simulation => CacheStage::Monitor,
        Tap::Source | Tap::Clip => return Ok(None),
    };
    derived_key(
        sequence,
        time_us,
        stage,
        &Derivation {
            target: tap.name(),
            display_adaptation: None,
            graph_revision: sequence.revision,
            backend_precision: precision,
            lut_digest: Some(lut_digest),
            codec: "unencoded",
        },
    )
    .map(Some)
}
