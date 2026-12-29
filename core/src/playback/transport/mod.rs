mod clock;
mod files;
mod ring;
mod run;

#[cfg(test)]
mod tests;

use super::mix::needs_realign;
use crate::audio::mixdown::Mixdown;
use crate::media::ndk::open_audio_out;
use crate::model::{Media, Project, Us};
use crate::reference::timeline::source::source_choice;
use crate::render::output::active_sequence;
use files::OpenFiles;
use run::{Job, OpenOutput, Run, SharedFiles};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

type Located = Result<(i32, i64, i64), String>;

const END_TOLERANCE_US: Us = 50_000;
const SEEK_TOLERANCE_US: Us = 40_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Paused,
    Playing,
    Ended,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status {
    pub state: State,
    pub position_us: Us,
}

pub struct Transport {
    project: Project,
    files: SharedFiles,
    open: OpenOutput,
    volume: Arc<AtomicU32>,
    end_us: Us,
    base_us: Us,
    run: Option<Run>,
    error: Option<String>,
}

fn locate(media: &Media) -> String {
    source_choice(media, false).location().to_owned()
}

impl Transport {
    pub fn open(
        project: Project,
        resolve: &mut dyn FnMut(&str) -> Located,
    ) -> Result<Self, String> {
        let end_us = active_sequence(&project)?.duration_us();
        let mut opened = HashMap::new();
        for uri in Mixdown::new(&project, 0, end_us, &locate)?.uris() {
            opened.insert(uri.clone(), resolve(&uri)?);
        }
        Ok(Self::with_files(
            project,
            Arc::new(OpenFiles(opened)),
            open_audio_out,
        ))
    }

    fn with_files(project: Project, files: SharedFiles, open: OpenOutput) -> Self {
        let end_us = active_sequence(&project).map_or(0, |sequence| sequence.duration_us());
        Self {
            project,
            files,
            open,
            volume: Arc::new(AtomicU32::new(1.0f32.to_bits())),
            end_us,
            base_us: 0,
            run: None,
            error: None,
        }
    }

    pub fn set_volume(&self, volume: f32) {
        self.volume
            .store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn play(&mut self) -> Result<(), String> {
        self.error = None;
        if self.run.is_some() {
            return Ok(());
        }
        if self.base_us >= self.end_us - END_TOLERANCE_US {
            self.base_us = 0;
        }
        self.start()
    }

    pub fn pause(&mut self) {
        self.base_us = self.position_us();
        self.run = None;
    }

    pub fn seek(&mut self, position_us: Us) -> Result<(), String> {
        let target = position_us.clamp(0, self.end_us);
        if self.run.is_some() && !needs_realign(self.position_us(), target, SEEK_TOLERANCE_US) {
            return Ok(());
        }
        let playing = self.run.take().is_some();
        self.base_us = target;
        if playing { self.start() } else { Ok(()) }
    }

    pub fn status(&mut self) -> Status {
        let Some(run) = &self.run else {
            return self.stopped(self.idle_state());
        };
        if let Some(error) = run.failure() {
            self.error = Some(error);
            self.pause();
            return self.stopped(State::Failed);
        }
        if run.ended() {
            self.base_us = self.end_us;
            self.run = None;
            return self.stopped(State::Ended);
        }
        if run.disconnected() {
            self.pause();
            return self.stopped(State::Paused);
        }
        Status {
            state: State::Playing,
            position_us: self.position_us(),
        }
    }

    fn idle_state(&self) -> State {
        if self.error.is_some() {
            State::Failed
        } else {
            State::Paused
        }
    }

    fn stopped(&self, state: State) -> Status {
        Status {
            state,
            position_us: self.base_us,
        }
    }

    fn position_us(&self) -> Us {
        match &self.run {
            Some(run) => clock::position_us(run.from_us, run.frames_played(), self.end_us),
            None => self.base_us,
        }
    }

    fn start(&mut self) -> Result<(), String> {
        let mixdown = Mixdown::new(&self.project, self.base_us, self.end_us, &locate)?;
        self.run = Some(Run::start(Job {
            mixdown,
            files: self.files.clone(),
            volume: self.volume.clone(),
            open: self.open,
            from_us: self.base_us,
        }));
        Ok(())
    }
}

impl Drop for Transport {
    fn drop(&mut self) {
        if let Some(run) = self.run.take() {
            run.finish();
        }
    }
}
