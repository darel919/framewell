use super::ducking::{DuckPlan, plan};
use super::reader::Reader;
use super::tracks::audio_tracks;
use super::{Files, frame};
use crate::model::{AudioEffect, Clip, Media, Project, Us};
use crate::reference::timeline::selection::{media_of, plays_sound};

pub(super) struct Segment {
    pub(super) clip: Clip,
    pub(super) uri: String,
    pub(super) gain_db: f32,
    pub(super) pan: f32,
    pub(super) effects: Vec<AudioEffect>,
    pub(super) start: i64,
    pub(super) end: i64,
    pub(super) offset: Us,
    pub(super) duck: Option<usize>,
    reader: Option<Reader>,
}

pub(super) struct Plan {
    pub(super) segments: Vec<Segment>,
    pub(super) ducks: Vec<DuckPlan>,
}

pub(super) fn segments(
    project: &Project,
    range: (Us, Us),
    locate: &dyn Fn(&Media) -> String,
) -> Result<Plan, String> {
    let mut segments = Vec::new();
    let mut ducks = Vec::new();
    for track in audio_tracks(project)? {
        let mut duck = None;
        for clip in &track.clips {
            let media = media_of(project, clip);
            let from = clip.start_us.max(range.0);
            let to = clip.end_us().min(range.1);
            if from < to && plays_sound(clip, media) {
                let media = media.ok_or("Missing audio source")?;
                let mut effects = clip.audio_effects.clone();
                effects.extend_from_slice(&track.effects);
                if duck.is_none()
                    && let Some(ducking) = &track.ducking
                    && let Some(found) = plan(project, ducking, locate)?
                {
                    ducks.push(found);
                    duck = Some(ducks.len() - 1);
                }
                segments.push(Segment {
                    clip: clip.clone(),
                    uri: locate(media),
                    gain_db: track.gain_db,
                    pan: track.pan,
                    effects,
                    start: frame(from - range.0),
                    end: frame(to - range.0),
                    offset: from - clip.start_us,
                    duck,
                    reader: None,
                });
            }
        }
    }
    Ok(Plan { segments, ducks })
}

impl Segment {
    pub(super) fn mix(
        &mut self,
        files: &dyn Files,
        start: i64,
        end: i64,
        mix: &mut [f32],
        curves: &[Vec<f32>],
    ) -> Result<(), String> {
        let from = self.start.max(start);
        let to = self.end.min(end);
        if from >= to {
            return Ok(());
        }
        if self.reader.is_none() {
            self.reader = Some(Reader::open(files, self)?);
        }
        let reader = self.reader.as_mut().ok_or("Missing audio reader")?;
        let samples = &mut mix[((from - start) * 2) as usize..((to - start) * 2) as usize];
        let curve = self.duck.and_then(|index| curves.get(index));
        reader.add(&self.clip, curve.map(Vec::as_slice), samples)?;
        if to == self.end {
            self.reader = None;
        }
        Ok(())
    }
}
