pub fn oriented_size(rotation: i32, (width, height): (usize, usize)) -> (usize, usize) {
    if matches!(rotation, 90 | 270) {
        (height, width)
    } else {
        (width, height)
    }
}

pub fn unrotated(
    (x, y): (usize, usize),
    rotation: i32,
    (width, height): (usize, usize),
) -> (usize, usize) {
    match rotation {
        90 => (y, height.saturating_sub(1 + x)),
        180 => (width.saturating_sub(1 + x), height.saturating_sub(1 + y)),
        270 => (width.saturating_sub(1 + y), x),
        _ => (x, y),
    }
}

#[cfg(test)]
mod tests {
    use super::{oriented_size, unrotated};

    const WIDTH: usize = 2;
    const HEIGHT: usize = 3;

    fn source_indices(rotation: i32) -> Vec<usize> {
        let (width, height) = oriented_size(rotation, (WIDTH, HEIGHT));
        (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|point| {
                let (x, y) = unrotated(point, rotation, (WIDTH, HEIGHT));
                y * WIDTH + x
            })
            .collect()
    }

    #[test]
    fn a_quarter_turn_swaps_the_axes_and_a_half_turn_keeps_them() {
        assert_eq!(oriented_size(0, (WIDTH, HEIGHT)), (2, 3));
        assert_eq!(oriented_size(180, (WIDTH, HEIGHT)), (2, 3));
        assert_eq!(oriented_size(90, (WIDTH, HEIGHT)), (3, 2));
        assert_eq!(oriented_size(270, (WIDTH, HEIGHT)), (3, 2));
    }

    #[test]
    fn each_rotation_reads_the_source_rows_in_the_turned_order() {
        assert_eq!(source_indices(0), vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(source_indices(90), vec![4, 2, 0, 5, 3, 1]);
        assert_eq!(source_indices(180), vec![5, 4, 3, 2, 1, 0]);
        assert_eq!(source_indices(270), vec![1, 3, 5, 0, 2, 4]);
    }

    #[test]
    fn every_rotation_visits_each_source_pixel_exactly_once() {
        for rotation in [0, 90, 180, 270] {
            let mut visited = source_indices(rotation);
            visited.sort_unstable();
            assert_eq!(visited, (0..WIDTH * HEIGHT).collect::<Vec<_>>());
        }
    }

    #[test]
    fn coordinates_outside_the_picture_saturate_instead_of_wrapping() {
        assert_eq!(unrotated((9, 9), 180, (WIDTH, HEIGHT)), (0, 0));
    }
}
