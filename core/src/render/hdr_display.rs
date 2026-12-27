use crate::color::hdr::Hdr;
use crate::model::{Clip, ColourIntent, Media, Project, Renderer, Track, Us};
use crate::monitor::HdrTransfer;
use crate::reference::timeline::dissolve::{dissolve_end_us, outgoing_of};
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::reference::timeline::source::{clip_colour, clip_source_choice};
use crate::render::output::active_sequence;
use serde::{Deserialize, Serialize};

const HDR_TYPE_HDR10: i32 = 2;
const HDR_TYPE_HLG: i32 = 3;
const HDR_TYPE_HDR10_PLUS: i32 = 4;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HdrRequest {
    pub project: Box<Project>,
    #[serde(default)]
    pub clip: Option<crate::model::Clip>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RangeRequest {
    pub project: Box<Project>,
    #[serde(default)]
    pub software: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PreviewRange {
    Sdr,
    Hdr,
    ToneMappedMixed,
    ToneMappedSoftware,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SequenceMaster {
    Sdr,
    Pq,
    Hlg,
    Unresolved,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DisplayFacts {
    pub hdr_types: Option<Vec<i32>>,
    pub window_hdr: bool,
    pub surface_hdr: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerRequest {
    pub project: Box<Project>,
    #[serde(default)]
    pub software: bool,
    #[serde(default)]
    pub proxies: bool,
    #[serde(default)]
    pub grade_unavailable: bool,
    #[serde(default)]
    pub source: bool,
    #[serde(default)]
    pub media3: bool,
    #[serde(default)]
    pub media3_lut_eight_bit: bool,
    #[serde(default)]
    pub display: DisplayFacts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Transform {
    Sdr,
    HdrPreview,
    SdrSimulation,
    Approximate,
    Provisional,
    Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    HdrClipsMapped,
    SoftwareRenderer,
    SdrOutput,
    DisplayUnreported,
    DisplayNotHdr,
    WindowNotHdr,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerStatus {
    pub master: SequenceMaster,
    pub transform: Transform,
    pub reason: Option<Reason>,
    pub wants_hdr_window: bool,
    pub proxy: bool,
    pub grade_unavailable: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub grade_lut_eight_bit: bool,
}

pub fn timeline_hdr(project: &Project) -> Option<Hdr> {
    uniform(&visible_transfers(project))
}

pub fn preview_range(project: &Project, software: bool) -> PreviewRange {
    let transfers = visible_transfers(project);
    if transfers.iter().all(Option::is_none) {
        PreviewRange::Sdr
    } else if software {
        PreviewRange::ToneMappedSoftware
    } else if uniform(&transfers).is_some() {
        PreviewRange::Hdr
    } else {
        PreviewRange::ToneMappedMixed
    }
}

pub fn sequence_master(project: &Project) -> SequenceMaster {
    let Ok(sequence) = active_sequence(project) else {
        return SequenceMaster::Unresolved;
    };
    let policy = &sequence.colour_policy;
    match policy.master() {
        Some(ColourIntent::Rec709) => SequenceMaster::Sdr,
        Some(ColourIntent::Pq) => SequenceMaster::Pq,
        Some(ColourIntent::Hlg) => SequenceMaster::Hlg,
        Some(ColourIntent::Automatic) | None if policy.legacy => inferred_master(project),
        Some(ColourIntent::Automatic) | None => SequenceMaster::Unresolved,
    }
}

pub fn has_hdr_contributor(project: &Project) -> bool {
    has_hdr_contributor_within(project, None)
}

pub fn has_hdr_contributor_within(project: &Project, window: Option<(Us, Us)>) -> bool {
    let Ok(sequence) = active_sequence(project) else {
        return false;
    };
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .filter_map(|index| sequence.tracks.get(index))
        .any(|track| {
            window_clips(track, window)
                .into_iter()
                .any(|clip| clip_is_hdr(project, clip))
        })
}

pub fn window_clips(track: &Track, window: Option<(Us, Us)>) -> Vec<&Clip> {
    let Some((start, end)) = window else {
        return track.clips.iter().filter(|clip| clip.enabled).collect();
    };
    let mut clips: Vec<&Clip> = track
        .clips
        .iter()
        .filter(|clip| clip.enabled && clip.start_us < end && clip.end_us() > start)
        .collect();
    for incoming in track
        .clips
        .iter()
        .filter(|clip| clip.enabled && clip.transition_in.is_some())
    {
        let dissolves_in_window = incoming.start_us < end
            && dissolve_end_us(incoming).is_some_and(|dissolve_end| dissolve_end > start);
        if dissolves_in_window {
            clips.extend(outgoing_of(track, incoming).and_then(|index| track.clips.get(index)));
        }
    }
    clips
}

fn clip_is_hdr(project: &Project, clip: &Clip) -> bool {
    let converts_to_hdr = clip.lut_path.is_some()
        && clip.lut_kind == crate::model::LutKind::Conversion
        && !clip.lut_colour_space.is_rec709();
    converts_to_hdr
        || media_of(project, clip)
            .and_then(|media| clip_hdr(media, clip))
            .is_some()
}

fn inferred_master(project: &Project) -> SequenceMaster {
    let transfers = visible_transfers(project);
    if transfers.iter().all(Option::is_none) {
        return SequenceMaster::Sdr;
    }
    match uniform(&transfers) {
        Some(Hdr::Pq) => SequenceMaster::Pq,
        Some(Hdr::Hlg) => SequenceMaster::Hlg,
        None => SequenceMaster::Unresolved,
    }
}

pub fn viewer_status(request: &ViewerRequest, renderer: Renderer) -> ViewerStatus {
    let master = sequence_master(&request.project);
    let software = request.software || renderer == Renderer::Software;
    let managed = super::mastering::managed(&request.project);
    let (transform, reason, wants_hdr_window) = if managed && !request.source {
        managed_view(
            master,
            request.media3,
            software,
            renderer,
            has_hdr_contributor(&request.project),
            &request.display,
        )
    } else {
        decide(
            master,
            request.source,
            software,
            has_hdr_clips(&request.project),
        )
    };
    ViewerStatus {
        master,
        transform,
        reason,
        wants_hdr_window,
        proxy: !request.source && proxy_in_use(&request.project, request.proxies),
        grade_unavailable: request.grade_unavailable,
        grade_lut_eight_bit: request.media3
            && request.media3_lut_eight_bit
            && grades_with_lut(&request.project),
    }
}

fn grades_with_lut(project: &Project) -> bool {
    let Ok(sequence) = active_sequence(project) else {
        return false;
    };
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .filter_map(|index| sequence.tracks.get(index))
        .flat_map(|track| &track.clips)
        .any(|clip| clip.enabled && clip.lut_path.is_some())
}

type Decision = (Transform, Option<Reason>, bool);

fn managed_view(
    master: SequenceMaster,
    media3: bool,
    software: bool,
    renderer: Renderer,
    hdr_clips: bool,
    display: &DisplayFacts,
) -> Decision {
    if media3 {
        return (Transform::Approximate, None, false);
    }
    match master {
        SequenceMaster::Pq | SequenceMaster::Hlg
            if !software && matches!(renderer, Renderer::OpenGlEs | Renderer::Vulkan) =>
        {
            hdr_master(master, display)
        }
        SequenceMaster::Pq | SequenceMaster::Hlg => simulated(Reason::SdrOutput, false),
        _ => decide(master, false, false, hdr_clips),
    }
}

fn decide(master: SequenceMaster, source: bool, software: bool, hdr_clips: bool) -> Decision {
    if source {
        return (Transform::Source, None, false);
    }
    match master {
        SequenceMaster::Unresolved => (Transform::Provisional, None, false),
        SequenceMaster::Sdr => (
            Transform::Sdr,
            hdr_clips.then_some(Reason::HdrClipsMapped),
            false,
        ),
        SequenceMaster::Pq | SequenceMaster::Hlg if software => {
            simulated(Reason::SoftwareRenderer, false)
        }
        SequenceMaster::Pq | SequenceMaster::Hlg => simulated(Reason::SdrOutput, false),
    }
}

fn hdr_master(master: SequenceMaster, display: &DisplayFacts) -> Decision {
    let Some(types) = display.hdr_types.as_deref() else {
        return simulated(Reason::DisplayUnreported, false);
    };
    if !types.iter().any(|&hdr_type| accepts(master, hdr_type)) {
        return simulated(Reason::DisplayNotHdr, false);
    }
    if !display.window_hdr {
        return simulated(Reason::WindowNotHdr, true);
    }
    if !display.surface_hdr {
        return simulated(Reason::SdrOutput, true);
    }
    (Transform::HdrPreview, None, true)
}

pub fn local_hdr_transfer(project: &Project) -> Option<HdrTransfer> {
    if !super::mastering::managed(project) {
        return None;
    }
    match sequence_master(project) {
        SequenceMaster::Pq => Some(HdrTransfer::Pq),
        SequenceMaster::Hlg => Some(HdrTransfer::Hlg),
        SequenceMaster::Sdr | SequenceMaster::Unresolved => None,
    }
}

fn simulated(reason: Reason, wants_hdr_window: bool) -> Decision {
    (Transform::SdrSimulation, Some(reason), wants_hdr_window)
}

fn accepts(master: SequenceMaster, hdr_type: i32) -> bool {
    match master {
        SequenceMaster::Pq => matches!(hdr_type, HDR_TYPE_HDR10 | HDR_TYPE_HDR10_PLUS),
        SequenceMaster::Hlg => hdr_type == HDR_TYPE_HLG,
        SequenceMaster::Sdr | SequenceMaster::Unresolved => false,
    }
}

fn has_hdr_clips(project: &Project) -> bool {
    visible_transfers(project).iter().any(Option::is_some)
}

fn proxy_in_use(project: &Project, proxies: bool) -> bool {
    visible_sources(project)
        .any(|(clip, media)| clip_source_choice(media, clip, proxies).is_proxy())
}

fn visible_sources(project: &Project) -> impl Iterator<Item = (&Clip, &Media)> {
    let sequence = active_sequence(project).ok();
    track_list(project, TrackList::VisibleVideo)
        .into_iter()
        .filter_map(move |index| sequence?.tracks.get(index))
        .flat_map(|track| track.clips.iter())
        .filter(|clip| clip.enabled)
        .filter_map(move |clip| media_of(project, clip).map(|media| (clip, media)))
}

fn visible_transfers(project: &Project) -> Vec<Option<Hdr>> {
    visible_sources(project)
        .map(|(clip, media)| clip_hdr(media, clip))
        .collect()
}

fn clip_hdr(media: &Media, clip: &Clip) -> Option<Hdr> {
    if clip_source_choice(media, clip, false).is_proxy() {
        None
    } else {
        Hdr::of(clip_colour(media, clip))
    }
}

fn uniform(transfers: &[Option<Hdr>]) -> Option<Hdr> {
    let first = (*transfers.first()?)?;
    transfers
        .iter()
        .all(|transfer| *transfer == Some(first))
        .then_some(first)
}

#[cfg(test)]
mod tests;
