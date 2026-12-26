use super::segment::Segment;
use super::{BLOCK, Files, RATE, frame, time};
use crate::audio::EffectChain;
use crate::compositor::fade_gain;
use crate::media::decode::stream::{Source, Stream};
use crate::model::Clip;
use crate::render::audio_plan::{ShapingPlan, gains};
use std::collections::VecDeque;

pub(super) struct Reader {
    stream: Stream<Box<dyn Source + Send>>,
    chain: EffectChain,
    plan: ShapingPlan,
    skip: usize,
    input: VecDeque<f32>,
    position: i64,
    duration: i64,
    latency: usize,
}

impl Reader {
    pub(super) fn open(files: &dyn Files, segment: &Segment) -> Result<Self, String> {
        let clip = &segment.clip;
        let start = clip.source_in_us + segment.offset;
        let stream = Stream::new(files.pcm(&segment.uri, start)?, RATE as u32);
        let plan = gains(
            clip,
            segment.gain_db,
            segment.pan,
            clip.start_us + segment.offset,
        );
        let chain = EffectChain::new(&segment.effects, RATE as u32);
        Ok(Self {
            skip: frame(start - stream.origin_us()).max(0) as usize * 2,
            latency: chain.latency_frames(),
            stream,
            chain,
            plan,
            position: 0,
            duration: segment.end - segment.start,
            input: VecDeque::new(),
        })
    }

    pub(super) fn add(&mut self, clip: &Clip, mix: &mut [f32]) -> Result<(), String> {
        let skip = std::mem::take(&mut self.latency) * 2;
        let mut samples = vec![0.0; mix.len() + skip];
        let frames = (samples.len() / 2).min((self.duration - self.position).max(0) as usize);
        self.fill(&mut samples[..frames * 2])?;
        for stereo in samples.as_chunks_mut::<2>().0 {
            let at = clip.start_us + self.plan.clip_offset_us + time(self.position);
            let gain = self.plan.gain * fade_gain(clip, at);
            stereo[0] *= gain * self.plan.left_gain;
            stereo[1] *= gain * self.plan.right_gain;
            self.position += 1;
        }
        self.chain.process(&mut samples);
        for (target, sample) in mix.iter_mut().zip(&samples[skip..]) {
            *target += sample;
        }
        Ok(())
    }

    fn fill(&mut self, output: &mut [f32]) -> Result<(), String> {
        while self.input.len() < output.len() {
            let Some(chunk) = self.stream.next_chunk()? else {
                if self.position == 0 && self.input.is_empty() {
                    return Err("The selected audio clip decoded no samples".into());
                }
                if self.duration - self.position > BLOCK * 3 {
                    return Err("Audio ended before the selected clip".into());
                }
                break;
            };
            let drop = self.skip.min(chunk.len());
            self.skip -= drop;
            self.input.extend(&chunk[drop..]);
        }
        let count = self.input.len().min(output.len());
        for (target, value) in output.iter_mut().zip(self.input.drain(..count)) {
            *target = value;
        }
        Ok(())
    }
}
