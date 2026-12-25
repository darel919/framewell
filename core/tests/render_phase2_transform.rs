use framewell_core::model::Transform;
use framewell_core::render::transform::{Canvas, output_to_source, visible_quad};

const CANVAS: Canvas = Canvas {
    input_aspect: 1.0,
    output_aspect: 2.0,
};

fn assert_quad(actual: [[f32; 2]; 4], expected: [[f32; 2]; 4]) {
    for (got, want) in actual.iter().zip(expected) {
        assert!(
            (got[0] - want[0]).abs() < 1e-4 && (got[1] - want[1]).abs() < 1e-4,
            "{actual:?} != {expected:?}"
        );
    }
}

#[test]
fn unit_square_follows_scale_rotation_position_and_crop() {
    let turned = Transform {
        x: 0.5,
        scale: 0.5,
        rotation: 90.0,
        ..Transform::default()
    };
    assert_quad(
        visible_quad(&turned, CANVAS),
        [[1.5, -0.5], [1.5, 0.5], [0.5, 0.5], [0.5, -0.5]],
    );

    let cropped = Transform {
        crop_left: 0.25,
        crop_right: 0.25,
        ..Transform::default()
    };
    assert_quad(
        visible_quad(&cropped, CANVAS),
        [[-0.5, -1.0], [0.5, -1.0], [0.5, 1.0], [-0.5, 1.0]],
    );
}

#[test]
fn points_outside_the_crop_or_frame_have_no_source_sample() {
    let cropped = Transform {
        crop_left: 0.25,
        crop_right: 0.25,
        ..Transform::default()
    };
    let inside = output_to_source([0.4, 0.0], &cropped, CANVAS).expect("point is inside the crop");
    assert!((inside[0] - 0.7).abs() < 1e-4 && (inside[1] - 0.5).abs() < 1e-4);
    assert_eq!(output_to_source([0.6, 0.0], &cropped, CANVAS), None);
    assert_eq!(
        output_to_source([3.0, 0.0], &Transform::default(), CANVAS),
        None
    );
}
