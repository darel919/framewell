use super::{Backend, Cause, Ledger, Report, Session, Span};
use crate::model::{Clip, ClipKind, Project};
use crate::playback::dissolve::{TailPiece, tail_pieces};
use crate::reference::timeline::segment::Segment;
use crate::reference::timeline::segmenter::track_segments;
use crate::reference::timeline::selection::{TrackList, track_list};
use crate::render::effects::{builtin_effects, contract_violations};
use crate::render::gles::intended_stages;
use crate::render::output::active_sequence;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Obligation {
    pub clip_id: String,
    pub stage: String,
    pub span: Span,
    pub completed: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    project: Box<Project>,
    span: Span,
    use_proxies: bool,
    ledger: Ledger,
}

pub fn begin(request: Plan) -> Result<Ledger, String> {
    let violations: Vec<_> = builtin_effects()
        .iter()
        .flat_map(contract_violations)
        .collect();
    if !violations.is_empty() {
        return Err(violations.join("; "));
    }
    let mut ledger = request.ledger;
    ledger.obligations = planned(&request.project, request.span, request.use_proxies)?;
    ledger.clear_unobserved(request.span);
    Ok(ledger)
}

fn planned(project: &Project, span: Span, use_proxies: bool) -> Result<Vec<Obligation>, String> {
    let sequence = active_sequence(project)?;
    let window = (span.start_us, span.end_us);
    let mut result = Vec::new();
    for index in track_list(project, TrackList::PictureTracks) {
        let Some(track) = sequence.tracks.get(index) else {
            continue;
        };
        for segment in track_segments(project, &track.id, window.0, window.1)? {
            match segment {
                Segment::Clip {
                    start_us,
                    end_us,
                    clip_index,
                }
                | Segment::Generator {
                    start_us,
                    end_us,
                    clip_index,
                } => {
                    add(
                        &mut result,
                        track.clips.get(clip_index),
                        Span { start_us, end_us },
                    );
                }
                Segment::Title { .. } | Segment::Gap { .. } => {}
            }
        }
        for piece in tail_pieces(project, &track.id, window, false, use_proxies, true)? {
            let (clip, span) = tail_span(piece, &track.clips);
            add(&mut result, clip, span);
        }
    }
    for index in track_list(project, TrackList::VisibleVideo) {
        let Some(track) = sequence.tracks.get(index) else {
            continue;
        };
        for clip in track
            .clips
            .iter()
            .filter(|clip| clip.enabled && clip.kind == ClipKind::Adjustment)
        {
            let active = Span {
                start_us: clip.start_us.max(span.start_us),
                end_us: clip.end_us().min(span.end_us),
            };
            if active.start_us < active.end_us {
                add(&mut result, Some(clip), active);
            }
        }
    }
    Ok(result)
}

fn tail_span(piece: TailPiece, clips: &[Clip]) -> (Option<&Clip>, Span) {
    let (index, start_us, end_us) = match piece {
        TailPiece::Clip {
            clip_index,
            start_us,
            end_us,
        }
        | TailPiece::Generator {
            clip_index,
            start_us,
            end_us,
        }
        | TailPiece::Hold {
            clip_index,
            start_us,
            end_us,
            ..
        } => (Some(clip_index), start_us, end_us),
        TailPiece::Gap { start_us, end_us } => (None, start_us, end_us),
    };
    (
        index.and_then(|index| clips.get(index)),
        Span { start_us, end_us },
    )
}

fn add(result: &mut Vec<Obligation>, clip: Option<&Clip>, span: Span) {
    let Some(clip) = clip else { return };
    result.extend(intended_stages(clip).into_iter().map(|stage| Obligation {
        clip_id: clip.id.clone(),
        stage: stage.to_owned(),
        span,
        completed: false,
    }));
}

pub(super) const UNOBSERVED: &str = "Required stage had no completed draw in its planned segment";

pub fn finish(ledger: Ledger) -> Ledger {
    let mut session = Session::resume(super::Intent::Export, ledger);
    session.finish_obligations();
    session.ledger().clone()
}

pub(super) fn report(obligation: &Obligation) -> Report<'_> {
    Report {
        clip_id: &obligation.clip_id,
        backend: Backend::Media3,
        span: obligation.span,
        stage: &obligation.stage,
        cause: Cause::NotScheduled,
        reason: UNOBSERVED,
    }
}
