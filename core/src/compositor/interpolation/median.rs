use super::grid::Grid;

pub fn smooth(field: &Grid<2>) -> Grid<2> {
    Grid::from_fn(field.width(), field.height(), |x, y| {
        let mut neighbours = [[0.0_f32; 9]; 2];
        for (index, (dx, dy)) in (0..9).map(|i| (i % 3 - 1, i / 3 - 1)).enumerate() {
            let vector = field.texel(x as isize + dx, y as isize + dy);
            neighbours[0][index] = vector[0];
            neighbours[1][index] = vector[1];
        }
        neighbours.map(|mut values| {
            values.sort_by(f32::total_cmp);
            values[4]
        })
    })
}
