use crate::model::Us;
use serde::Deserialize;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Envelope {
    pub start_us: Us,
    pub duration_us: Us,
    pub hop_us: Us,
    #[serde(skip)]
    pub values: Vec<f32>,
}

impl Envelope {
    pub fn with_values(self, values: Vec<f32>) -> Self {
        Self { values, ..self }
    }

    pub fn end_us(&self) -> Us {
        self.start_us + self.duration_us
    }
}
