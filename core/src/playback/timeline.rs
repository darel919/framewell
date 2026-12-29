use crate::model::Us;
use serde::Deserialize;

const MICROS_PER_MILLI: Us = 1_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Timeline {
    starts_us: Vec<Us>,
    speeds: Vec<f32>,
}

impl Timeline {
    pub fn index_at(&self, time_us: Us) -> usize {
        self.starts_us
            .partition_point(|&start| start <= time_us)
            .saturating_sub(1)
    }

    pub fn offset_ms(&self, index: usize, time_us: Us) -> Result<i64, String> {
        let elapsed_us = (time_us - self.start(index)?).max(0);
        let speed = f64::from(self.speed(index)?);
        Ok((elapsed_us as f64 * speed / MICROS_PER_MILLI as f64) as i64)
    }

    pub fn project_us(&self, index: usize, position_ms: i64) -> Result<Us, String> {
        let speed = f64::from(self.speed(index)?);
        let scaled_us = (position_ms * MICROS_PER_MILLI) as f64 / speed;
        Ok(self.start(index)? + scaled_us as Us)
    }

    fn start(&self, index: usize) -> Result<Us, String> {
        self.starts_us
            .get(index)
            .copied()
            .ok_or_else(|| format!("timeline index {index} is out of range"))
    }

    fn speed(&self, index: usize) -> Result<f32, String> {
        self.speeds
            .get(index)
            .copied()
            .ok_or_else(|| format!("timeline index {index} is out of range"))
    }
}

pub fn still_duration_ms(duration_us: Us) -> i64 {
    (duration_us / MICROS_PER_MILLI).max(1)
}
