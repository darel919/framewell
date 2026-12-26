use super::*;
use crate::media::decode::format::{Layout, PCM_FLOAT};
use crate::media::decode::stream::Event;
use crate::model::{Clip, Media, MediaKind, Track, TrackKind};
use std::cell::RefCell;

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

fn locate(media: &Media) -> String {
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
fn a_track_that_the_engine_cannot_mix_is_reported() {
    let mut project = project();
    assert!(engine_mixes_all(&project));
    project.sequences[0].tracks[0].clips[0].speed = 2.0;
    assert!(!engine_mixes_all(&project));
}
