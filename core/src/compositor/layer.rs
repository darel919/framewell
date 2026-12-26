use super::frame::Frame;
use super::transition::ActiveTransition;
use crate::color::master::Master;
use crate::model::{Clip, Us};
use crate::render::Lut3d;

#[derive(Debug, Clone, Copy)]
pub struct Layer<'a> {
    pub source: &'a Frame,
    pub clip: &'a Clip,
    pub lut: Option<&'a Lut3d>,
    pub transition: Option<ActiveTransition>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    Display,
    Mastered(Master),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Output {
    pub width: usize,
    pub height: usize,
    pub time_us: Us,
    pub domain: Domain,
}
