use super::range::ExportRange;
use super::timing::{index_at_or_after, nominal, time_us};
use crate::model::Rate;
use serde::{Deserialize, Serialize};

const CHUNK_SECONDS: i64 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChunkSpan {
    pub index: usize,
    pub start_us: i64,
    pub end_us: i64,
}

impl ChunkSpan {
    pub fn playhead_at(self, fraction: f32) -> i64 {
        self.start_us + ((self.end_us - self.start_us) as f32 * fraction) as i64
    }
}

pub fn plan(range: ExportRange, rate: Rate) -> Result<Vec<ChunkSpan>, String> {
    let chunk_us = time_us(rate, CHUNK_SECONDS * nominal(rate));
    if chunk_us <= 0 {
        return Err("chunk length must be positive".to_owned());
    }
    let count = ((range.duration_us() + chunk_us - 1) / chunk_us).max(0);
    Ok((0..count)
        .map(|index| {
            let start_us = range.start_us + index * chunk_us;
            ChunkSpan {
                index: index as usize,
                start_us,
                end_us: (start_us + chunk_us).min(range.end_us),
            }
        })
        .collect())
}

pub fn plan_native(range: ExportRange, rate: Rate) -> Result<Vec<ChunkSpan>, String> {
    let frames_per_chunk = CHUNK_SECONDS * nominal(rate);
    let step = usize::try_from(frames_per_chunk)
        .ok()
        .filter(|step| *step > 0)
        .ok_or("invalid native chunk length")?;
    let end = index_at_or_after(rate, range.end_us.saturating_sub(range.start_us));
    Ok((0..end)
        .step_by(step)
        .enumerate()
        .map(|(index, first)| ChunkSpan {
            index,
            start_us: range.start_us + time_us(rate, first),
            end_us: if end - first <= frames_per_chunk {
                range.end_us
            } else {
                range.start_us + time_us(rate, first + frames_per_chunk)
            },
        })
        .collect())
}

pub fn pending(spans: Vec<ChunkSpan>, checkpointed: &[usize]) -> Vec<ChunkSpan> {
    spans
        .into_iter()
        .filter(|span| !checkpointed.contains(&span.index))
        .collect()
}
