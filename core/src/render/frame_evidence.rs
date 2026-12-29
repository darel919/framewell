use crate::model::{Clip, ClipKind, ColorGrade, Project, Transform};
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::render::cache_identity::content_digest;
use crate::render::output::active_sequence;
use crate::render::scopes::signal::Signal;
use crate::render::software::plan::SourceNeed;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};

pub const FRAME_EVIDENCE_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cadence {
    Paused,
    Playback,
}

impl Cadence {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "paused" => Self::Paused,
            "playback" => Self::Playback,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Paused => "paused",
            Self::Playback => "playback",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultStatus {
    Unmeasured,
    Clear,
    Held,
}

impl FaultStatus {
    pub fn name(self) -> &'static str {
        match self {
            Self::Unmeasured => "unmeasured",
            Self::Clear => "clear",
            Self::Held => "held",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameFacts {
    pub time_us: i64,
    pub dimensions: (usize, usize),
    pub sampled_extent: Option<(usize, usize)>,
    pub plan_hash: u64,
    pub source_ids: Vec<String>,
    pub proxy_ids: Vec<String>,
    pub signal: Option<Signal>,
    pub precision: Option<i32>,
    pub fault: FaultStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameEvidence {
    pub sequence_id: String,
    pub sequence_revision: u64,
    pub time_us: i64,
    pub frame_index: i64,
    pub timebase: (u32, u32),
    pub source_ids: Vec<String>,
    pub proxy_ids: Vec<String>,
    pub plan_hash: u64,
    pub stages: Vec<&'static str>,
    pub stage: Option<&'static str>,
    pub segment_pts_us: Option<i64>,
    pub cadence: Option<Cadence>,
    pub signal: Option<Signal>,
    pub precision: Option<i32>,
    pub dimensions: (usize, usize),
    pub sampled_extent: Option<(usize, usize)>,
    pub fault: FaultStatus,
}

impl FrameEvidence {
    pub fn describe(project: &Project, facts: FrameFacts) -> Result<Self, String> {
        let sequence = active_sequence(project)?;
        let timebase = (sequence.fps_num, sequence.fps_den);
        Ok(Self {
            sequence_id: sequence.id.clone(),
            sequence_revision: sequence.revision,
            time_us: facts.time_us,
            frame_index: frame_index(facts.time_us, timebase),
            timebase,
            source_ids: facts.source_ids,
            proxy_ids: facts.proxy_ids,
            plan_hash: facts.plan_hash,
            stages: stages(project, facts.time_us)?,
            stage: None,
            segment_pts_us: None,
            cadence: None,
            signal: facts.signal,
            precision: facts.precision,
            dimensions: facts.dimensions,
            sampled_extent: facts.sampled_extent,
            fault: facts.fault,
        })
    }

    pub fn to_json(&self) -> Value {
        json!({
            "version": FRAME_EVIDENCE_VERSION,
            "sequenceId": self.sequence_id,
            "sequenceRevision": self.sequence_revision,
            "timeUs": self.time_us,
            "frameIndex": self.frame_index,
            "timebase": { "num": self.timebase.0, "den": self.timebase.1 },
            "sourceIds": self.source_ids,
            "proxyIds": self.proxy_ids,
            "planHash": format!("{:016x}", self.plan_hash),
            "stages": self.stages,
            "stage": self.stage,
            "segmentPtsUs": self.segment_pts_us,
            "cadence": self.cadence.map(Cadence::name),
            "signal": self.signal.map(Signal::name),
            "gamut": self.signal.map(Signal::gamut),
            "precision": self.precision,
            "dimensions": extent(self.dimensions),
            "sampledExtent": self.sampled_extent.map(extent),
            "faultStatus": self.fault.name(),
        })
    }
}

fn extent((width, height): (usize, usize)) -> Value {
    json!({ "width": width, "height": height })
}

pub fn frame_index(time_us: i64, timebase: (u32, u32)) -> i64 {
    let (numerator, denominator) = timebase;
    let fps = f64::from(numerator) / f64::from(denominator.max(1));
    (time_us as f64 * fps / 1_000_000.0).round() as i64
}

pub fn source_ids<'a>(needs: impl IntoIterator<Item = &'a SourceNeed>) -> Vec<String> {
    let mut ids: Vec<String> = needs
        .into_iter()
        .map(|need| need.media_id.clone())
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

pub fn proxy_ids(project: &Project, needs: &[SourceNeed]) -> Vec<String> {
    needs
        .iter()
        .filter(|need| is_proxy(project, need))
        .map(|need| content_digest(proxy_key(need).as_bytes()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub fn proxy_contents(project: &Project, needs: &[SourceNeed]) -> String {
    needs
        .iter()
        .filter(|need| is_proxy(project, need))
        .map(proxy_key)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join(",")
}

fn is_proxy(project: &Project, need: &SourceNeed) -> bool {
    project.media.iter().any(|media| {
        media.id == need.media_id
            && media.uri != need.location
            && media.proxy_path.as_deref() == Some(need.location.as_str())
    })
}

fn proxy_key(need: &SourceNeed) -> String {
    format!("{}@{}", need.location, file_stamp(&need.location))
}

pub fn file_stamp(path: &str) -> String {
    std::fs::metadata(path).map_or_else(
        |_| "missing".to_owned(),
        |meta| {
            let modified = meta
                .modified()
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |span| span.as_nanos());
            format!("{}:{modified}", meta.len())
        },
    )
}

pub fn plan_hash(project: &Project, lut_digest: &str) -> Result<u64, String> {
    let plan_text = serde_json::to_string(project).map_err(|error| error.to_string())?;
    Ok(hash_text(&format!("{plan_text}\n{lut_digest}")))
}

pub fn lut_contents(project: &Project) -> Result<String, String> {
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

fn stages(project: &Project, time_us: i64) -> Result<Vec<&'static str>, String> {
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

fn hash_text(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}
