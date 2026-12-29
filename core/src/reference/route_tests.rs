use super::route::{Span, bypassed, spans};
use crate::model::{
    Clip, ClipKind, ColorGrade, FilmGrain, Generator, Keyframe, Project, Track, TrackKind,
    Transform,
};

fn generator_clip(id: &str, start_us: i64, duration_us: i64) -> Clip {
    Clip {
        id: id.into(),
        kind: ClipKind::Generator,
        start_us,
        duration_us,
        generator: Some(Generator {
            reference_tone: true,
            ..Generator::default()
        }),
        ..Clip::default()
    }
}

fn graded_generator_project() -> Project {
    let mut clip = Clip {
        transform: Transform {
            x: 0.25,
            opacity: 0.5,
            ..Transform::default()
        },
        color: ColorGrade {
            saturation: 0.2,
            ..ColorGrade::default()
        },
        lut_path: Some("look.cube".into()),
        film_grain: Some(FilmGrain::default()),
        ..generator_clip("g", 0, 2_000_000)
    };
    clip.keyframes
        .insert("transform.x".into(), vec![Keyframe::default()]);
    let mut project = Project::default();
    project.sequences[0].tracks.push(Track {
        id: "v1".into(),
        kind: TrackKind::Video,
        clips: vec![clip],
        ..Track::default()
    });
    project
}

#[test]
fn the_bypass_resets_creative_fields_on_the_copy_and_keeps_the_tone() {
    let project = graded_generator_project();
    let copy = bypassed(&project);
    let original = &project.sequences[0].tracks[0].clips[0];
    let clip = &copy.sequences[0].tracks[0].clips[0];
    assert_eq!(original.transform.x, 0.25);
    assert_eq!(clip.transform, Transform::default());
    assert_eq!(clip.color, ColorGrade::default());
    assert_eq!(clip.lut_path, None);
    assert_eq!(clip.film_grain, None);
    assert!(clip.keyframes.is_empty());
    assert_eq!(clip.duration_us, 2_000_000);
    assert_eq!(clip.generator, original.generator);
}

#[test]
fn the_route_is_offered_where_a_generator_is_the_topmost_clip() {
    let mut project = Project::default();
    project.sequences[0].tracks.push(Track {
        id: "v1".into(),
        kind: TrackKind::Video,
        clips: vec![generator_clip("g", 0, 2_000_000)],
        ..Track::default()
    });
    project.sequences[0].tracks.push(Track {
        id: "v2".into(),
        kind: TrackKind::Video,
        clips: vec![Clip {
            id: "t".into(),
            kind: ClipKind::Title,
            start_us: 500_000,
            duration_us: 500_000,
            ..Clip::default()
        }],
        ..Track::default()
    });
    assert_eq!(
        spans(&project),
        Ok(vec![
            Span {
                start_us: 0,
                end_us: 500_000,
            },
            Span {
                start_us: 1_000_000,
                end_us: 2_000_000,
            },
        ])
    );
}
