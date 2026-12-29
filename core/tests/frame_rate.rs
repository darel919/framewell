use framewell_core::edit::{Command, EditError, History, Scope, TimelineEdit, apply};
use framewell_core::model::{
    Clip, ClipKind, ConformMode, FIRST_SEQUENCE_ID, Marker, Media, MediaKind, Project, Rate,
    Sequence, Track, TrackKind,
};

const NTSC_FILM: (u32, u32) = (24_000, 1_001);
const NTSC_VIDEO: (u32, u32) = (30_000, 1_001);
const ALL_RATES: [(u32, u32); 8] = [
    NTSC_FILM,
    NTSC_VIDEO,
    (60_000, 1_001),
    (24, 1),
    (25, 1),
    (30, 1),
    (50, 1),
    (60, 1),
];

fn rate((num, den): (u32, u32)) -> Rate {
    Rate::new(num, den).expect("positive rate")
}

fn media(frame_rate: Option<(u32, u32)>) -> Media {
    Media {
        id: "m1".into(),
        kind: MediaKind::Video,
        duration_us: 60_000_000,
        frame_rate: frame_rate.map(rate),
        ..Media::default()
    }
}

fn clip(id: &str, start_us: i64, duration_us: i64) -> Clip {
    Clip {
        id: id.into(),
        kind: ClipKind::Media,
        media_id: Some("m1".into()),
        start_us,
        duration_us,
        source_in_us: start_us,
        ..Clip::default()
    }
}

fn project(fps: (u32, u32), media: Media, clips: Vec<Clip>) -> Project {
    Project {
        sequences: vec![Sequence {
            id: FIRST_SEQUENCE_ID.into(),
            fps_num: fps.0,
            fps_den: fps.1,
            tracks: vec![Track {
                id: "v1".into(),
                kind: TrackKind::Video,
                clips,
                ..Track::default()
            }],
            ..Sequence::default()
        }],
        media: vec![media],
        ..Project::default()
    }
}

fn clips(project: &Project) -> &[Clip] {
    &project.sequences[0].tracks[0].clips
}

fn set_rate(fps: (u32, u32)) -> Command {
    Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::SetSequenceRate {
            fps_num: fps.0,
            fps_den: fps.1,
        },
    )
}

fn interpret(clip_id: &str) -> Command {
    Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::SetClipConform {
            clip_id: clip_id.into(),
            mode: ConformMode::InterpretAtSequenceRate,
        },
    )
}

#[test]
fn frame_times_stay_exact_over_multi_hour_spans() {
    let film = rate(NTSC_FILM);
    assert_eq!(film.time_of(24_000), 1_001_000_000);
    assert_eq!(film.time_of(864_000_000), 36_036_000_000_000);
    assert_eq!(film.frames(36_036_000_000_000), 864_000_000);

    let video = rate(NTSC_VIDEO);
    assert_eq!(video.time_of(30_000), 1_001_000_000);
    assert_eq!(video.time_of(1_080_000_000), 36_036_000_000_000);
    assert_eq!(video.frames(36_036_000_000_000), 1_080_000_000);

    for fps in ALL_RATES {
        let rate = rate(fps);
        for frame in (0..5_000_000).step_by(7_919) {
            let time = rate.time_of(frame);
            assert_eq!(rate.frames(time), frame, "{fps:?} frame {frame}");
            assert_eq!(
                rate.snap(time),
                time,
                "{fps:?} frame {frame} is on the grid"
            );
        }
    }
}

#[test]
fn rate_change_keeps_adjacent_clips_touching_and_undoable() {
    let mut project = project(
        (24, 1),
        media(Some((24, 1))),
        vec![clip("a", 0, 1_000_000), clip("b", 1_000_000, 2_500_000)],
    );
    project.sequences[0].markers.push(Marker {
        id: "mk".into(),
        time_us: 500_000,
        ..Marker::default()
    });
    let before = project.clone();
    let mut history = History::new(8);
    history.record(Scope::Sequence(FIRST_SEQUENCE_ID.into()), before.clone());

    apply(&mut project, set_rate(NTSC_VIDEO)).expect("rate change applies");

    let [first, second] = clips(&project) else {
        panic!("two clips expected");
    };
    assert_eq!(first.start_us, 0);
    assert_eq!(first.end_us(), second.start_us, "no gap or overlap");
    assert_eq!(second.start_us, 1_001_000);
    assert_eq!(second.end_us(), 3_503_500);
    assert_eq!(project.sequences[0].markers[0].time_us, 500_500);
    assert_eq!(
        (project.sequences[0].fps_num, project.sequences[0].fps_den),
        NTSC_VIDEO
    );

    assert!(undo(&mut history, &mut project));
    let mut expected = before;
    expected.sequences[0].revision = project.sequences[0].revision;
    assert_eq!(project, expected);
}

#[test]
fn rate_change_refuses_a_clip_that_would_shrink_to_nothing() {
    let mut project = project((60, 1), media(Some((60, 1))), vec![clip("tiny", 0, 20_000)]);
    let before = project.clone();

    let result = apply(&mut project, set_rate((24, 1)));

    assert_eq!(
        result,
        Err(EditError::Invalid(
            "the new frame rate would shrink a clip to nothing"
        ))
    );
    assert_eq!(project, before);
}

#[test]
fn interpreting_a_25_fps_clip_on_24_fps_sets_speed_and_returns_to_real_time() {
    let mut project = project((24, 1), media(Some((25, 1))), vec![clip("a", 0, 1_000_000)]);

    apply(&mut project, interpret("a")).expect("interpret applies");
    let interpreted = &clips(&project)[0];
    assert!((interpreted.speed - 0.96).abs() < 1e-6);
    assert_eq!(interpreted.duration_us, 1_041_667);
    assert_eq!(
        interpreted.conform_mode,
        ConformMode::InterpretAtSequenceRate
    );

    let real_time = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::SetClipConform {
            clip_id: "a".into(),
            mode: ConformMode::RealTime,
        },
    );
    apply(&mut project, real_time).expect("real time applies");
    let restored = &clips(&project)[0];
    assert_eq!(restored.speed, 1.0);
    assert_eq!(restored.duration_us, 1_000_000);
    assert_eq!(restored.conform_mode, ConformMode::RealTime);
}

#[test]
fn sequence_rate_change_never_alters_an_interpreted_speed() {
    let mut project = project((24, 1), media(Some((25, 1))), vec![clip("a", 0, 1_000_000)]);
    apply(&mut project, interpret("a")).expect("interpret applies");

    apply(&mut project, set_rate((25, 1))).expect("rate change applies");

    let clip = &clips(&project)[0];
    assert!((clip.speed - 0.96).abs() < 1e-6);
    assert_eq!(clip.conform_mode, ConformMode::InterpretAtSequenceRate);
    assert_eq!(clip.duration_us, 1_040_000);
}

#[test]
fn interpret_is_refused_without_a_source_rate_and_leaves_the_project_unchanged() {
    let mut project = project((24, 1), media(None), vec![clip("a", 0, 1_000_000)]);
    let before = project.clone();

    let result = apply(&mut project, interpret("a"));

    assert_eq!(
        result,
        Err(EditError::Invalid(
            "this media has no known frame rate to interpret"
        ))
    );
    assert_eq!(project, before);
}

#[test]
fn interpret_is_refused_when_the_longer_clip_would_overlap_its_neighbour() {
    let mut project = project(
        (24, 1),
        media(Some((25, 1))),
        vec![clip("a", 0, 1_000_000), clip("b", 1_000_000, 1_000_000)],
    );
    let before = project.clone();

    let result = apply(&mut project, interpret("a"));

    assert_eq!(
        result,
        Err(EditError::Overlap {
            track_id: "v1".into(),
            clip_id: "a".into(),
        })
    );
    assert_eq!(project, before);
}

#[test]
fn leaving_interpret_restores_the_manual_speed() {
    let mut doubled = clip("a", 0, 1_000_000);
    doubled.speed = 2.0;
    let mut project = project((24, 1), media(Some((25, 1))), vec![doubled]);
    let real_time = Command::timeline(
        FIRST_SEQUENCE_ID,
        TimelineEdit::SetClipConform {
            clip_id: "a".into(),
            mode: ConformMode::RealTime,
        },
    );

    apply(&mut project, interpret("a")).expect("interpret applies");
    apply(&mut project, real_time).expect("real time applies");

    assert_eq!(clips(&project)[0].speed, 2.0);
    assert_eq!(clips(&project)[0].duration_us, 1_000_000);
}

fn undo(history: &mut History, project: &mut Project) -> bool {
    match history
        .prepare_undo(project, FIRST_SEQUENCE_ID)
        .expect("undo prepares")
    {
        Some(step) => {
            *project = history.commit(step);
            true
        }
        None => false,
    }
}
