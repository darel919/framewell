use super::evidence::{Cadence, Evidence, FaultStatus, frame_index};
use super::identity::Identity;
use super::route::{Route, Subject, Target, Timeline, decide};
use super::signal::Signal;
use super::tap::Tap;
use crate::color::hdr::Hdr;
use crate::interpretation::effective_input;
use crate::model::{Clip, ClipKind, ColorGrade, Project, Sequence, Transform, Us};
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::render::cache_identity::{CacheStage, Derivation, content_digest, derived_key};
use crate::render::hdr_display::{PreviewRange, SequenceMaster, preview_range, sequence_master};
use crate::render::output::active_sequence;
use crate::render::software::plan::{SourceNeed, needs, preview_size};
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};

pub struct Prepared<'a> {
    pub tap: Tap,
    pub project: Cow<'a, Project>,
    pub time_us: Us,
    pub needs: Vec<SourceNeed>,
    pub route: Route,
    pub identity: Identity,
    pub evidence: Evidence,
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
    let plan_text = serde_json::to_string(&*scoped).map_err(|error| error.to_string())?;
    let lut_digest = lut_contents(&scoped)?;
    let plan_hash = hash_text(&format!("{plan_text}\n{lut_digest}"));
    let timebase = (sequence.fps_num, sequence.fps_den);
    let range = source_range(&scoped, clip_id, &needs, tap);
    let route = decide(target);
    let (signal, precision) = match &route {
        Route::Analyze(analysis) => (Some(analysis.signal), Some(analysis.depth)),
        Route::Unavailable(_) => (None, None),
    };
    let precision_name = format!("{precision:?}");
    let derived = sequence_key(sequence, tap, time_us, &precision_name, &lut_digest)?;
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
        evidence: Evidence {
            sequence_id: sequence.id.clone(),
            sequence_revision: sequence.revision,
            time_us,
            frame_index: frame_index(time_us, timebase),
            timebase,
            source_ids: source_ids(&needs),
            plan_hash,
            stages: stages(&scoped, time_us)?,
            cadence: Cadence::Paused,
            signal,
            precision,
            sampled_extent: size,
            fault: FaultStatus::Unmeasured,
        },
        project: scoped,
        needs,
        range,
        size,
    })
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
    effective_input(media, clip).signal.full_range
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

fn find_clip<'p>(project: &'p Project, clip_id: &str) -> Option<&'p Clip> {
    let sequence = active_sequence(project).ok()?;
    sequence
        .tracks
        .iter()
        .flat_map(|track| track.clips.iter())
        .find(|clip| clip.id == clip_id)
}

fn stages(project: &Project, time_us: Us) -> Result<Vec<&'static str>, String> {
    let sequence = active_sequence(project)?;
    let mut stages = BTreeSet::new();
    for index in track_list(project, TrackList::VisibleVideo) {
        let Some(track) = sequence.tracks.get(index) else {
            continue;
        };
        for clip in track
            .clips
            .iter()
            .filter(|clip| clip.enabled && (clip.start_us..clip.end_us()).contains(&time_us))
        {
            clip_stages(clip, &mut stages);
        }
    }
    Ok(stages.into_iter().collect())
}

fn clip_stages(clip: &Clip, stages: &mut BTreeSet<&'static str>) {
    let flags = [
        (clip.kind == ClipKind::Adjustment, "adjustment"),
        (clip.color != ColorGrade::default(), "grade"),
        (clip.lut_path.is_some(), "lut"),
        (clip.mask.is_some(), "mask"),
        (clip.film_grain.is_some(), "grain"),
        (clip.chroma_key.is_some(), "chromaKey"),
        (clip.background_matte.is_some(), crate::matting::STAGE),
        (
            clip.transition_in.is_some() || clip.transition_out.is_some(),
            "transition",
        ),
        (clip.fade_in_us > 0 || clip.fade_out_us > 0, "fade"),
        (clip.transform != Transform::default(), "transform"),
        (!clip.keyframes.is_empty(), "keyframes"),
        ((clip.speed - 1.0).abs() > f32::EPSILON, "retime"),
        (clip.text.is_some(), "text"),
    ];
    stages.extend(
        flags
            .into_iter()
            .filter(|(present, _)| *present)
            .map(|(_, name)| name),
    );
}

fn source_ids(needs: &[SourceNeed]) -> Vec<String> {
    let mut ids: Vec<String> = needs.iter().map(|need| need.media_id.clone()).collect();
    ids.sort();
    ids.dedup();
    ids
}

fn lut_contents(project: &Project) -> Result<String, String> {
    let sequence = active_sequence(project)?;
    Ok(sequence
        .tracks
        .iter()
        .flat_map(|track| &track.clips)
        .filter_map(|clip| clip.lut_path.as_deref())
        .map(|path| {
            std::fs::read(path)
                .map_or_else(|_| "unreadable".to_owned(), |bytes| content_digest(&bytes))
        })
        .collect::<Vec<_>>()
        .join(","))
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

fn hash_text(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}
