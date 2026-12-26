use super::*;
use crate::media::decode::format::{Layout, PCM_FLOAT};
use crate::media::decode::stream::Event;
use crate::model::{Clip, Ducking, Keyframe, Media, MediaKind, Track, TrackKind};
use std::cell::RefCell;
use std::collections::HashMap;

pub(crate) struct Constant {
    sent: Vec<Event>,
}

impl Constant {
    pub(crate) fn new(frames: usize) -> Self {
        let layout = Layout {
            channels: 2,
            rate: RATE as u32,
            encoding: PCM_FLOAT,
        };
        let bytes = (0..frames * 2).flat_map(|_| 0.5f32.to_ne_bytes()).collect();
        Self {
            sent: vec![Event::End, Event::Frames(bytes), Event::Format(layout)],
        }
    }
}

impl Source for Constant {
    fn origin_us(&self) -> i64 {
        0
    }

    fn next_event(&mut self) -> Result<Event, String> {
        Ok(self.sent.pop().unwrap_or(Event::End))
    }
}

pub(super) struct Tape {
    origin_us: Us,
    sent: Vec<Event>,
}

impl Tape {
    fn new(mono: &[f32], origin_us: Us) -> Self {
        let layout = Layout {
            channels: 2,
            rate: RATE as u32,
            encoding: PCM_FLOAT,
        };
        let mut sent = vec![Event::End];
        for chunk in mono.chunks(4096).rev() {
            let bytes = chunk
                .iter()
                .flat_map(|&value| [value, value])
                .flat_map(f32::to_ne_bytes)
                .collect();
            sent.push(Event::Frames(bytes));
        }
        sent.push(Event::Format(layout));
        Self { origin_us, sent }
    }
}

impl Source for Tape {
    fn origin_us(&self) -> i64 {
        self.origin_us
    }

    fn next_event(&mut self) -> Result<Event, String> {
        Ok(self.sent.pop().unwrap_or(Event::End))
    }
}

pub(super) struct Library(pub(super) HashMap<String, Vec<f32>>);

impl Files for Library {
    fn pcm(&self, uri: &str, start_us: Us) -> Result<Box<dyn Source + Send>, String> {
        let signal = self.0.get(uri).ok_or("Unknown audio source")?;
        let first = (frame(start_us) as usize).min(signal.len());
        Ok(Box::new(Tape::new(&signal[first..], start_us)))
    }
}

pub(super) fn render(project: &Project, range: (Us, Us), files: &dyn Files) -> Vec<f32> {
    let mut mixdown = Mixdown::new(project, range.0, range.1, &locate).unwrap();
    let count = mixdown.frames();
    let mut left = Vec::new();
    for start in (0..count).step_by(BLOCK as usize) {
        let end = (start + BLOCK).min(count);
        let mut block = vec![0.0; ((end - start) * 2) as usize];
        mixdown.mix(files, start, end, &mut block).unwrap();
        left.extend(block.chunks(2).map(|frame| frame[0]));
    }
    left
}

#[derive(Default)]
struct Recorded(RefCell<Vec<(String, Us)>>);

impl Files for Recorded {
    fn pcm(&self, uri: &str, start_us: Us) -> Result<Box<dyn Source + Send>, String> {
        self.0.borrow_mut().push((uri.to_owned(), start_us));
        Ok(Box::new(Constant::new(48_000)))
    }
}

pub(crate) fn project() -> Project {
    let mut project = Project::default();
    project.media.push(Media {
        id: "m".into(),
        uri: "sound.wav".into(),
        kind: MediaKind::Audio,
        has_audio: true,
        ..Media::default()
    });
    let clip = Clip {
        id: "c".into(),
        media_id: Some("m".into()),
        duration_us: 500_000,
        ..Clip::default()
    };
    project.sequences[0].tracks.push(Track {
        id: "a1".into(),
        kind: TrackKind::Audio,
        clips: vec![clip],
        ..Track::default()
    });
    project
}

pub(super) fn locate(media: &Media) -> String {
    media.uri.clone()
}

#[test]
fn mixing_from_the_middle_opens_the_source_at_that_offset() {
    let files = Recorded::default();
    let mut mixdown = Mixdown::new(&project(), 250_000, 500_000, &locate).unwrap();
    assert_eq!(mixdown.frames(), 12_000);
    assert_eq!(mixdown.uris(), vec!["sound.wav".to_owned()]);
    let mut block = vec![0.0; BLOCK as usize * 2];
    mixdown.mix(&files, 0, BLOCK, &mut block).unwrap();
    assert_eq!(
        files.0.borrow().as_slice(),
        [("sound.wav".to_owned(), 250_000)]
    );
    assert!((block[100] - 0.5).abs() < 1e-3);
}

#[test]
fn speed_changes_ramps_and_ducking_are_mixed_by_the_engine() {
    let mut project = project();
    assert!(engine_mixes_all(&project));
    project.sequences[0].tracks[0].clips[0].speed = 2.0;
    assert!(engine_mixes_all(&project));
    project.sequences[0].tracks[0].clips[0].speed_keys = vec![
        Keyframe {
            time_us: 0,
            value: 1.0,
            ..Keyframe::default()
        },
        Keyframe {
            time_us: 400_000,
            value: 3.0,
            ..Keyframe::default()
        },
    ];
    assert!(engine_mixes_all(&project));
    project.sequences[0].tracks[0].ducking = Some(Ducking::default());
    assert!(engine_mixes_all(&project));
}

#[test]
fn a_clip_with_an_unusable_speed_is_left_to_the_fallback() {
    let mut project = project();
    project.sequences[0].tracks[0].clips[0].speed = 0.0;
    assert!(!engine_mixes_all(&project));
}
