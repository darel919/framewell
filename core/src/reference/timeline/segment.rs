use crate::model::Us;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Segment {
    Clip {
        start_us: Us,
        end_us: Us,
        clip_index: usize,
    },
    Title {
        start_us: Us,
        end_us: Us,
        clip_index: usize,
    },
    Generator {
        start_us: Us,
        end_us: Us,
        clip_index: usize,
    },
    Gap {
        start_us: Us,
        end_us: Us,
        black: bool,
    },
}
