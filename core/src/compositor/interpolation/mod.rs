mod grid;
mod luma;
mod median;
mod search;
mod warp;

use super::Frame;
use crate::render::retime::levels;
use grid::Grid;
use search::Level;
use std::cell::RefCell;

const CACHED_FIELDS: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub struct MotionField {
    field: Grid<2>,
}

thread_local! {
    static FIELDS: RefCell<Vec<(String, MotionField)>> = const { RefCell::new(Vec::new()) };
}

fn pixels(frame: &Frame) -> Grid<4> {
    Grid::from_fn(frame.width(), frame.height(), |x, y| frame.pixel(x, y))
}

fn premultiplied_grid(frame: &Frame) -> Grid<4> {
    Grid::from_fn(frame.width(), frame.height(), |x, y| {
        let [red, green, blue, alpha] = frame.pixel(x, y);
        [red * alpha, green * alpha, blue * alpha, alpha]
    })
}

fn picture(grid: &Grid<4>, colour: Option<crate::model::ColourTags>) -> Frame {
    Frame::from_fn(grid.width(), grid.height(), |x, y| {
        let [red, green, blue, alpha] = grid.texel(x as isize, y as isize);
        if alpha > 0.0 {
            [red / alpha, green / alpha, blue / alpha, alpha]
        } else {
            [0.0; 4]
        }
    })
    .with_colour(colour)
}

fn same_size(from: &Frame, to: &Frame) -> Result<(), String> {
    if (from.width(), from.height()) == (to.width(), to.height()) {
        return Ok(());
    }
    Err("The two source frames differ in size".into())
}

fn estimate_grids(from: &Grid<4>, to: &Grid<4>) -> MotionField {
    let (width, height) = (from.width(), from.height());
    let mut guess: Option<Grid<2>> = None;
    for level in levels(width as u32, height as u32) {
        let small = luma::plane(from, level.luma_width, level.luma_height, level.divisor);
        let other = luma::plane(to, level.luma_width, level.luma_height, level.divisor);
        let pass = Level {
            from: &small,
            to: &other,
            full_texel: [1.0 / width as f32, 1.0 / height as f32],
            step: level.step,
        };
        let cells = (level.cells_width as usize, level.cells_height as usize);
        guess = Some(search::search(&pass, guess.as_ref(), cells));
    }
    let field = guess.map_or_else(
        || Grid::from_fn(1, 1, |_, _| [0.0; 2]),
        |g| median::smooth(&g),
    );
    MotionField { field }
}

pub fn estimate(from: &Frame, to: &Frame) -> Result<MotionField, String> {
    same_size(from, to)?;
    Ok(estimate_grids(&pixels(from), &pixels(to)))
}

pub fn interpolate(
    field: &MotionField,
    from: &Frame,
    to: &Frame,
    weight: f32,
) -> Result<Frame, String> {
    same_size(from, to)?;
    let blended = warp::warp(
        &field.field,
        &premultiplied_grid(from),
        &premultiplied_grid(to),
        weight.clamp(0.0, 1.0),
    );
    Ok(picture(&blended, from.colour()))
}

pub fn blend_pair(key: &str, from: &Frame, to: &Frame, weight: f32) -> Result<Frame, String> {
    same_size(from, to)?;
    let cached = FIELDS.with_borrow(|fields| {
        fields
            .iter()
            .find(|(known, _)| known == key)
            .map(|(_, field)| field.clone())
    });
    let field = match cached {
        Some(field) => field,
        None => {
            let field = estimate(from, to)?;
            FIELDS.with_borrow_mut(|fields| {
                if fields.len() >= CACHED_FIELDS {
                    fields.remove(0);
                }
                fields.push((key.to_owned(), field.clone()));
            });
            field
        }
    };
    interpolate(&field, from, to, weight)
}
