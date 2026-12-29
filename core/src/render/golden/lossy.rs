use super::pixels::coordinates;
use crate::color::difference::summary::{Coordinate, Limits, Summary, summarise};
use crate::compositor::Frame;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub codec: String,
    pub profile: String,
    pub bitrate: i64,
    pub device: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Budget {
    pub uniform: Limits,
    pub edge: Limits,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Pass,
    Fail(String),
    Unqualified,
    Unmeasured,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Split {
    pub uniform: Option<Summary>,
    pub edge: Option<Summary>,
}

pub fn budget_for(table: &[(Route, Budget)], route: &Route) -> Option<Budget> {
    table
        .iter()
        .find(|entry| entry.0 == *route)
        .map(|entry| entry.1)
}

pub fn edge_mask(frame: &Frame) -> Vec<bool> {
    let (width, height) = (frame.width(), frame.height());
    coordinates(width, height)
        .map(|(x, y)| {
            let here = frame.pixel(x, y);
            neighbours(x, y, width, height).any(|(nx, ny)| frame.pixel(nx, ny) != here)
        })
        .collect()
}

pub fn split(samples: &[(Coordinate, f64)], edges: &[bool], width: usize) -> Split {
    let is_edge = |at: Coordinate| edges.get(at.1 * width + at.0).copied().unwrap_or(true);
    let (edge, uniform): (Vec<_>, Vec<_>) =
        samples.iter().copied().partition(|(at, _)| is_edge(*at));
    Split {
        uniform: summarise(&uniform),
        edge: summarise(&edge),
    }
}

pub fn judge(split: Option<&Split>, budget: Option<Budget>) -> Verdict {
    let Some(budget) = budget else {
        return Verdict::Unqualified;
    };
    let Some(split) = split else {
        return Verdict::Unmeasured;
    };
    let parts = [
        ("uniform patches", split.uniform, budget.uniform),
        ("edges", split.edge, budget.edge),
    ];
    let mut uncovered = false;
    for (name, summary, limits) in parts {
        match summary {
            Some(summary) if !limits.accepts(&summary) => {
                return Verdict::Fail(describe(name, &summary, limits));
            }
            Some(_) => {}
            None => uncovered = true,
        }
    }
    if uncovered {
        Verdict::Unmeasured
    } else {
        Verdict::Pass
    }
}

fn describe(name: &str, summary: &Summary, limits: Limits) -> String {
    format!(
        "{name}: mean {:.3} (limit {:.3}), max {:.3} (limit {:.3}) at {:?}",
        summary.mean, limits.mean, summary.max, limits.max, summary.worst
    )
}

fn neighbours(
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> impl Iterator<Item = (usize, usize)> {
    let left = x.checked_sub(1).map(|nx| (nx, y));
    let right = Some(x + 1).filter(|nx| *nx < width).map(|nx| (nx, y));
    let up = y.checked_sub(1).map(|ny| (x, ny));
    let down = Some(y + 1).filter(|ny| *ny < height).map(|ny| (x, ny));
    [left, right, up, down].into_iter().flatten()
}
