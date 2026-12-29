use crate::model::{Clip, Media, NewVisualClipSize, Project};

pub(super) fn apply(
    clip: &mut Clip,
    project: &Project,
    media: &Media,
    app_default: NewVisualClipSize,
) {
    let choice = project.new_visual_clip_size.unwrap_or(app_default);
    clip.blurred_background = choice == NewVisualClipSize::BlurredBackground;
    clip.transform.scale = match choice {
        NewVisualClipSize::Fit => 1.0,
        NewVisualClipSize::FillFrame => frame_cover_scale(project, media).unwrap_or(1.0),
        NewVisualClipSize::OriginalSize | NewVisualClipSize::BlurredBackground => {
            original_size_scale(project, media).unwrap_or(1.0)
        }
    };
}

fn frame_cover_scale(project: &Project, media: &Media) -> Option<f32> {
    let (width, height, sequence_width, sequence_height) = dimensions(project, media)?;
    let input_aspect = width as f32 / height as f32;
    let output_aspect = sequence_width as f32 / sequence_height as f32;
    Some((input_aspect / output_aspect).max(output_aspect / input_aspect))
}

fn original_size_scale(project: &Project, media: &Media) -> Option<f32> {
    let (width, height, sequence_width, sequence_height) = dimensions(project, media)?;
    Some((width as f32 / sequence_width as f32).max(height as f32 / sequence_height as f32))
}

fn dimensions(project: &Project, media: &Media) -> Option<(u32, u32, u32, u32)> {
    let target = project.sequence(&project.active_sequence_id)?;
    let (source_width, source_height) = display_dimensions(media);
    let dimensions = (source_width, source_height, target.width, target.height);
    (dimensions.0 > 0 && dimensions.1 > 0 && dimensions.2 > 0 && dimensions.3 > 0)
        .then_some(dimensions)
}

fn display_dimensions(media: &Media) -> (u32, u32) {
    let swaps_dimensions = media
        .still_evidence
        .as_ref()
        .is_some_and(|evidence| (5..=8).contains(&evidence.orientation));
    if swaps_dimensions {
        (media.height, media.width)
    } else {
        (media.width, media.height)
    }
}

#[cfg(test)]
mod tests {
    use super::apply;
    use crate::model::{Media, NewVisualClipSize, Project, Sequence, StillEvidence};
    use crate::render::transform::{Canvas, output_to_source};

    fn project() -> Project {
        let mut project = Project::default();
        project.sequences[0].width = 1920;
        project.sequences[0].height = 1080;
        project
    }

    fn portrait() -> Media {
        Media {
            width: 1080,
            height: 1920,
            ..Media::default()
        }
    }

    #[test]
    fn fill_frame_covers_a_landscape_sequence_with_a_portrait_source() {
        let project = project();
        let media = portrait();
        let mut clip = crate::model::Clip::default();
        apply(&mut clip, &project, &media, NewVisualClipSize::FillFrame);

        let input_aspect = media.width as f32 / media.height as f32;
        let target = project
            .sequence(&project.active_sequence_id)
            .expect("the active sequence exists");
        let output_aspect = target.width as f32 / target.height as f32;
        let canvas = Canvas {
            input_aspect,
            output_aspect,
        };
        let edge_x = output_aspect * 0.999;
        let corners = [
            [-edge_x, -0.999],
            [edge_x, -0.999],
            [edge_x, 0.999],
            [-edge_x, 0.999],
        ];

        assert!((clip.transform.scale - output_aspect / input_aspect).abs() < 0.0001);
        assert!(
            corners
                .into_iter()
                .all(|point| { output_to_source(point, &clip.transform, canvas).is_some() })
        );
    }

    #[test]
    fn fit_and_original_size_keep_their_distinct_scale_policies() {
        let project = project();
        let media = portrait();
        let mut fitted = crate::model::Clip::default();
        let mut original = crate::model::Clip::default();

        apply(&mut fitted, &project, &media, NewVisualClipSize::Fit);
        apply(
            &mut original,
            &project,
            &media,
            NewVisualClipSize::OriginalSize,
        );

        assert_eq!(fitted.transform.scale, 1.0);
        assert!((original.transform.scale - 1920.0 / 1080.0).abs() < 0.0001);
    }

    #[test]
    fn sizing_uses_the_active_sequence_raster() {
        let mut project = project();
        project.sequences.push(Sequence {
            id: "sequence-target".into(),
            width: 1080,
            height: 1920,
            ..Sequence::default()
        });
        project.active_sequence_id = "sequence-target".into();
        let mut clip = crate::model::Clip::default();

        apply(
            &mut clip,
            &project,
            &portrait(),
            NewVisualClipSize::OriginalSize,
        );

        assert_eq!(clip.transform.scale, 1.0);
    }

    #[test]
    fn exif_orientations_five_through_eight_swap_still_dimensions_for_sizing() {
        let project = project();
        for orientation in 5..=8 {
            let media = Media {
                still_evidence: Some(Box::new(StillEvidence {
                    orientation,
                    ..StillEvidence::default()
                })),
                ..portrait()
            };
            let mut clip = crate::model::Clip::default();

            apply(&mut clip, &project, &media, NewVisualClipSize::OriginalSize);

            assert_eq!(clip.transform.scale, 1.0, "orientation {orientation}");
        }
    }

    #[test]
    fn project_choice_overrides_the_app_default_for_new_clips() {
        let mut project = project();
        let media = portrait();
        project.new_visual_clip_size = Some(NewVisualClipSize::Fit);
        let mut clip = crate::model::Clip::default();

        apply(&mut clip, &project, &media, NewVisualClipSize::FillFrame);

        assert_eq!(clip.transform.scale, 1.0);
    }

    #[test]
    fn blurred_background_keeps_the_foreground_at_original_pixel_size() {
        let project = project();
        let media = portrait();
        let mut clip = crate::model::Clip::default();

        apply(
            &mut clip,
            &project,
            &media,
            NewVisualClipSize::BlurredBackground,
        );

        assert!(clip.blurred_background);
        assert!((clip.transform.scale - 1920.0 / 1080.0).abs() < 0.0001);
    }
}
