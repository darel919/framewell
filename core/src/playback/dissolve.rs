use crate::interpretation::effective_input;
use crate::model::{Clip, ColourTransfer, Media, MediaKind, Project, Track, Us};
use crate::playback::fallback::tail_us;
use crate::playback::tracks::active_tracks;
use crate::reference::timeline::classify::classify;
use crate::reference::timeline::dissolve::{dissolve_end_us, outgoing_of};
use crate::reference::timeline::segment::Segment;
use crate::reference::timeline::selection::{TrackList, find_track, media_of, track_list};
use crate::reference::timeline::source::{source_choice, source_time};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TailPiece {
    Clip {
        start_us: Us,
        end_us: Us,
        clip_index: usize,
    },
    Generator {
        start_us: Us,
        end_us: Us,
        clip_index: usize,
    },
    Hold {
        start_us: Us,
        end_us: Us,
        clip_index: usize,
        source_us: Us,
        name: String,
        blocked: bool,
        precision: HeldPrecision,
        media3_carries: bool,
    },
    Gap {
        start_us: Us,
        end_us: Us,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HeldPrecision {
    Sdr8,
    F16,
    Pq,
    Hlg,
}

impl HeldPrecision {
    pub fn media3_carries(self) -> bool {
        matches!(self, Self::Sdr8)
    }
}

#[derive(Clone, Copy)]
enum Footage<'a> {
    Generator,
    Media(&'a Media),
}

struct Tail<'a> {
    outgoing_index: usize,
    outgoing: &'a Clip,
    footage: Footage<'a>,
    start_us: Us,
    end_us: Us,
}

pub fn has_tail(project: &Project) -> bool {
    let tracks = active_tracks(project);
    track_list(project, TrackList::PictureTracks)
        .into_iter()
        .any(|index| !tails_of(project, &tracks[index]).is_empty())
}

pub fn tail_pieces(
    project: &Project,
    track_id: &str,
    window: (Us, Us),
    with_tail: bool,
    use_proxies: bool,
    _exporting: bool,
) -> Result<Vec<TailPiece>, String> {
    let track = find_track(project, track_id)?;
    let tails = tails_of(project, track);
    if tails.is_empty() {
        return Ok(Vec::new());
    }
    let window_end_us = window.1 + tail_us(project, with_tail);
    let mut pieces = Vec::new();
    let mut cursor = window.0;
    for tail in &tails {
        let span = (tail.start_us.max(cursor), tail.end_us.min(window_end_us));
        if span.1 <= span.0 {
            continue;
        }
        push_gap(&mut pieces, cursor, span.0);
        pieces.extend(footage(project, tail, span, use_proxies));
        cursor = span.1;
    }
    push_gap(&mut pieces, cursor, window_end_us);
    Ok(pieces)
}

fn tails_of<'a>(project: &'a Project, track: &'a Track) -> Vec<Tail<'a>> {
    let mut tails: Vec<Tail> = (0..track.clips.len())
        .filter_map(|index| tail_into(project, track, index))
        .collect();
    tails.sort_by_key(|tail| tail.start_us);
    tails
}

fn tail_into<'a>(project: &'a Project, track: &'a Track, index: usize) -> Option<Tail<'a>> {
    let incoming = &track.clips[index];
    footage_of(project, track, index)?;
    let end_us = dissolve_end_us(incoming)?.min(incoming.end_us());
    if end_us <= incoming.start_us {
        return None;
    }
    let outgoing_index = outgoing_of(track, incoming)?;
    Some(Tail {
        outgoing_index,
        outgoing: &track.clips[outgoing_index],
        footage: footage_of(project, track, outgoing_index)?,
        start_us: incoming.start_us,
        end_us,
    })
}

fn footage_of<'a>(project: &'a Project, track: &Track, index: usize) -> Option<Footage<'a>> {
    let clip = &track.clips[index];
    let media = media_of(project, clip);
    match classify(track.kind, index, clip, media, 0, 1) {
        Segment::Generator { .. } => Some(Footage::Generator),
        Segment::Clip { .. } => media.map(Footage::Media),
        _ => None,
    }
}

fn footage(
    project: &Project,
    tail: &Tail,
    (start_us, end_us): (Us, Us),
    use_proxies: bool,
) -> Vec<TailPiece> {
    let clip_index = tail.outgoing_index;
    let live = |end_us| TailPiece::Clip {
        start_us,
        end_us,
        clip_index,
    };
    let Footage::Media(media) = tail.footage else {
        return vec![TailPiece::Generator {
            start_us,
            end_us,
            clip_index,
        }];
    };
    if media.kind == MediaKind::Image {
        return vec![live(end_us)];
    }
    let last_us = tail_limit(tail.outgoing, media);
    let held_us = snapped(
        held_from_us(tail.outgoing, last_us, start_us, end_us),
        (start_us, end_us),
        tail_us(project, true),
    );
    let mut pieces = Vec::new();
    if held_us > start_us {
        pieces.push(live(held_us));
    }
    if held_us < end_us {
        let precision = held_precision(media, tail.outgoing);
        let (name, blocked) = match held_name(tail.outgoing, media, last_us, use_proxies) {
            Ok(name) => (name, false),
            Err(_) => (String::new(), true),
        };
        pieces.push(TailPiece::Hold {
            start_us: held_us,
            end_us,
            clip_index,
            source_us: last_us,
            name,
            blocked,
            precision,
            media3_carries: precision.media3_carries(),
        });
    }
    pieces
}

pub(crate) fn tail_limit(clip: &Clip, media: &Media) -> Us {
    if clip.reversed {
        0
    } else {
        media.duration_us.saturating_sub(1).max(0)
    }
}

fn held_from_us(clip: &Clip, last_us: Us, start_us: Us, end_us: Us) -> Us {
    let (mut low, mut high) = (start_us, end_us);
    while low < high {
        let middle = low + (high - low) / 2;
        let source = source_time(clip, middle);
        if (clip.reversed && source <= last_us) || (!clip.reversed && source >= last_us) {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    low
}

fn snapped(held_us: Us, (start_us, end_us): (Us, Us), frame_us: Us) -> Us {
    if end_us - held_us < frame_us {
        end_us
    } else if held_us - start_us < frame_us {
        start_us
    } else {
        held_us
    }
}

fn held_name(
    clip: &Clip,
    media: &Media,
    source_us: Us,
    use_proxies: bool,
) -> Result<String, String> {
    let location = source_choice(media, use_proxies);
    let key = crate::render::cache_identity::held_source_key(
        media,
        clip,
        location.location(),
        source_us,
    )?;
    Ok(format!("held-{key}"))
}

fn held_precision(media: &Media, clip: &Clip) -> HeldPrecision {
    let transfer = effective_input(media, clip).signal.transfer.or_else(|| {
        media.colour.and_then(|colour| match colour.transfer {
            ColourTransfer::Pq => Some(16),
            ColourTransfer::Hlg => Some(18),
            ColourTransfer::Sdr | ColourTransfer::Other => None,
        })
    });
    match transfer {
        Some(16) => HeldPrecision::Pq,
        Some(18) => HeldPrecision::Hlg,
        _ if source_depth(media) > 8 => HeldPrecision::F16,
        _ => HeldPrecision::Sdr8,
    }
}

fn source_depth(media: &Media) -> u8 {
    let Some(evidence) = media.colour_evidence.as_deref() else {
        return 8;
    };
    evidence
        .container
        .iter()
        .chain(&evidence.codec)
        .filter_map(|observation| observation.bit_depth)
        .chain(
            evidence
                .android_format
                .iter()
                .filter_map(|observation| observation.bit_depth),
        )
        .chain(
            evidence
                .decoder
                .iter()
                .filter_map(|decoder| decoder.output.bit_depth),
        )
        .max()
        .unwrap_or(8)
}

fn push_gap(pieces: &mut Vec<TailPiece>, start_us: Us, end_us: Us) {
    if end_us > start_us {
        pieces.push(TailPiece::Gap { start_us, end_us });
    }
}
