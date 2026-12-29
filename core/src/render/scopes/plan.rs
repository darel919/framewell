use super::identity::Identity;
use super::route::{Reason, Route, Subject, Target, Timeline, decide};
use super::signal::{Depth, Signal};
use super::tap::Tap;
use crate::color::hdr::Hdr;
use crate::model::{Clip, ClipKind, Project, Renderer, Sequence, Us, picture_held_fields};
use crate::playback::held_spans::held_at;
use crate::reference::timeline::source::{clip_signal, clip_source_choice};
use crate::render::cache_identity::{CacheStage, Derivation, derived_key};
use crate::render::frame_evidence::{
    self, FaultStatus, FrameEvidence, FrameFacts, lut_contents, source_ids,
};
use crate::render::hdr_display::{SequenceMaster, sequence_master};
use crate::render::output::active_sequence;
use crate::render::software::plan::needs_with_proxies;
use crate::render::software::plan::{SourceNeed, needs, preview_size};
use serde::Deserialize;
use std::borrow::Cow;
use std::hash::{DefaultHasher, Hash, Hasher};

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
    pub options: ScopePlanOptions,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ScopePlanOptions {
    pub exact_preview: bool,
    pub height_limit: Option<i64>,
    pub use_proxies: bool,
    pub effects: bool,
    pub native_preview: bool,
    pub zero_copy: bool,
    pub renderer: Option<Renderer>,
    pub proxy_revision: String,
}

impl Default for ScopePlanOptions {
    fn default() -> Self {
        Self {
            exact_preview: false,
            height_limit: None,
            use_proxies: false,
            effects: true,
            native_preview: true,
            zero_copy: false,
            renderer: None,
            proxy_revision: String::new(),
        }
    }
}

impl ScopePlanOptions {
    pub fn identity(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}:{}:{:?}:{}",
            self.exact_preview,
            self.height_limit
                .map_or_else(|| "full".to_owned(), |height| height.to_string()),
            self.use_proxies,
            self.effects,
            self.native_preview,
            self.zero_copy,
            self.renderer,
            self.proxy_revision,
        )
    }
}

const MAX_SCOPE_PIXELS: usize = 1_048_576;

pub fn prepare<'a>(
    project: &'a Project,
    tap: Tap,
    clip_id: Option<&str>,
    time_us: Us,
) -> Result<Prepared<'a>, String> {
    prepare_with_options(project, tap, clip_id, time_us, ScopePlanOptions::default())
}

pub fn prepare_with_options<'a>(
    project: &'a Project,
    tap: Tap,
    clip_id: Option<&str>,
    time_us: Us,
    options: ScopePlanOptions,
) -> Result<Prepared<'a>, String> {
    let sequence = active_sequence(project)?;
    let scoped = match clip_id {
        Some(id) if tap.is_clip_scoped() => Cow::Owned(isolate(project, id)),
        _ => Cow::Borrowed(project),
    };
    let size = requested_size(project, &options)?;
    let needs = if options.exact_preview {
        needs_with_proxies(&scoped, time_us, size, options.use_proxies)?
    } else {
        needs(&scoped, time_us, size)?
    };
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
    let range = source_range(&scoped, clip_id, &needs, tap, options.use_proxies);
    let mut route = if held_blocks(project, tap, clip_id, time_us) {
        Route::Unavailable(Reason::HeldValue)
    } else {
        decide(target)
    };
    if tap != Tap::Source
        && size
            .0
            .checked_mul(size.1)
            .is_none_or(|count| count > MAX_SCOPE_PIXELS)
    {
        route = Route::Unavailable(Reason::NoAccurateTap);
    }
    if tap != Tap::Source && options.exact_preview {
        let matches_preview = match options.renderer {
            Some(Renderer::Software) => !options.native_preview,
            Some(actual) => {
                options.native_preview
                    && crate::render::renderer::for_project(project.renderer, project).renderer
                        == actual
            }
            None => false,
        };
        if !matches_preview {
            route = Route::Unavailable(Reason::NoAccurateTap);
        }
    }
    let (signal, precision) = match &route {
        Route::Analyze(analysis) => (Some(analysis.signal), Some(analysis.depth)),
        Route::Unavailable(_) => (None, None),
    };
    let precision_name = format!("{precision:?}");
    let derived = sequence_key(sequence, tap, time_us, &precision_name, &contents)?;
    let context = options.identity();
    let mut hasher = DefaultHasher::new();
    plan_hash.hash(&mut hasher);
    context.hash(&mut hasher);
    let plan_hash = hasher.finish();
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
            context,
            route: route_identity(route),
        },
        evidence,
        project: scoped,
        needs,
        range,
        size,
        options,
    })
}

fn requested_size(project: &Project, options: &ScopePlanOptions) -> Result<(usize, usize), String> {
    if !options.exact_preview {
        return scope_size(project);
    }
    if options.height_limit.is_some_and(|height| height <= 0) {
        return Err("the preview height limit is invalid".to_owned());
    }
    let sequence = active_sequence(project)?;
    let requested =
        if options.renderer == Some(Renderer::Software) && options.height_limit.is_none() {
            preview_size(sequence)
        } else {
            let size = crate::export::geometry::scaled_to_height(
                crate::export::geometry::Size {
                    width: i64::from(sequence.width),
                    height: i64::from(sequence.height),
                },
                options.height_limit,
            );
            (
                usize::try_from(size.width).map_err(|error| error.to_string())?,
                usize::try_from(size.height).map_err(|error| error.to_string())?,
            )
        };
    bounded_size(requested)
}

fn bounded_size((mut width, mut height): (usize, usize)) -> Result<(usize, usize), String> {
    let pixels = width
        .checked_mul(height)
        .filter(|count| *count > 0)
        .ok_or_else(|| "the preview dimensions are invalid".to_owned())?;
    if pixels > MAX_SCOPE_PIXELS {
        let scale = (MAX_SCOPE_PIXELS as f64 / pixels as f64).sqrt();
        width = ((width as f64 * scale).floor() as usize).max(1);
        height = ((height as f64 * scale).floor() as usize).max(1);
        while width
            .checked_mul(height)
            .is_none_or(|count| count > MAX_SCOPE_PIXELS)
        {
            if width >= height && width > 1 {
                width -= 1;
            } else if height > 1 {
                height -= 1;
            } else {
                return Err("scope preview exceeds its sampling limit".to_owned());
            }
        }
    }
    Ok((width, height))
}

pub fn route_identity(route: Route) -> String {
    match route {
        Route::Analyze(analysis) => {
            format!(
                "analyze:{}:{}",
                analysis.signal.name(),
                analysis.depth.bits()
            )
        }
        Route::Unavailable(reason) => format!("unavailable:{}", reason.name()),
    }
}

pub fn scope_size(project: &Project) -> Result<(usize, usize), String> {
    bounded_size(preview_size(active_sequence(project)?))
}

fn source_range(
    project: &Project,
    clip_id: Option<&str>,
    needs: &[SourceNeed],
    tap: Tap,
    use_proxies: bool,
) -> Option<bool> {
    if tap != Tap::Source {
        return None;
    }
    let media_id = &needs.first()?.media_id;
    let media = project.media.iter().find(|media| &media.id == media_id)?;
    let clip = find_clip(project, clip_id?)?;
    (!clip_source_choice(media, clip, use_proxies).is_proxy())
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
    match sequence_master(project) {
        SequenceMaster::Sdr => Timeline::Sdr,
        SequenceMaster::Pq => Timeline::Hdr(Signal::Pq),
        SequenceMaster::Hlg => Timeline::Hdr(Signal::Hlg),
        SequenceMaster::Unresolved => Timeline::Unresolved,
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
