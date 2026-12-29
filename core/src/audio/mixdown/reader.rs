use super::direct::Direct;
use super::ducking::gain_at;
use super::retimed::{Feed, Integral, Retimer};
use super::segment::{Origin, Segment};
use super::tone::Tone;
use super::{Files, RATE, frame, time};
use crate::audio::EffectChain;
use crate::compositor::fade_gain;
use crate::media::decode::stream::{Source, Stream};
use crate::model::{Clip, Us};
use crate::render::audio_plan::{ShapingPlan, gains};
use crate::retime::{SpeedCurve, is_keyed, speed_curve};

type Pcm = Stream<Box<dyn Source + Send>>;

impl Feed for Pcm {
    fn next(&mut self) -> Result<Option<Vec<f32>>, String> {
        self.next_chunk()
    }
}

enum Input {
    Direct(Direct),
    Retimed(Retimer<Pcm>),
    Tone(Tone),
}

pub(super) struct Reader {
    input: Input,
    chain: EffectChain,
    plan: ShapingPlan,
    position: i64,
    duration: i64,
    latency: usize,
}

fn is_retimed(clip: &Clip) -> bool {
    is_keyed(clip) || clip.speed != 1.0
}

impl Reader {
    pub(super) fn open(files: &dyn Files, segment: &Segment) -> Result<Self, String> {
        let clip = &segment.clip;
        let duration = segment.end - segment.start;
        let input = match &segment.origin {
            Origin::Tone => Input::Tone(Tone::new(frame(clip.start_us + segment.offset))),
            Origin::Media(uri) => media_input(files, segment, uri, duration)?,
        };
        let chain = EffectChain::new(&segment.effects, RATE as u32);
        Ok(Self {
            latency: chain.latency_frames(),
            input,
            chain,
            plan: gains(
                clip,
                segment.gain_db,
                segment.pan,
                clip.start_us + segment.offset,
            ),
            position: 0,
            duration,
        })
    }

    pub(super) fn add(
        &mut self,
        clip: &Clip,
        ducking: Option<&[f32]>,
        mix: &mut [f32],
    ) -> Result<(), String> {
        let skip = std::mem::take(&mut self.latency) * 2;
        let mut samples = vec![0.0; mix.len() + skip];
        let frames = (samples.len() / 2).min((self.duration - self.position).max(0) as usize);
        self.fill(&mut samples[..frames * 2])?;
        for stereo in samples.as_chunks_mut::<2>().0 {
            let at = clip.start_us + self.plan.clip_offset_us + time(self.position);
            let ducked = ducking.map_or(1.0, |curve| gain_at(curve, at));
            let gain = self.plan.gain * fade_gain(clip, at) * ducked;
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
        match &mut self.input {
            Input::Direct(direct) => direct.fill(output),
            Input::Retimed(retimer) => retimer.fill(output),
            Input::Tone(tone) => {
                tone.fill(output);
                Ok(())
            }
        }
    }
}

fn media_input(
    files: &dyn Files,
    segment: &Segment,
    uri: &str,
    duration: i64,
) -> Result<Input, String> {
    let clip = &segment.clip;
    let curve = speed_curve(clip);
    let retimed = is_retimed(clip);
    let base = if retimed {
        curve.source_at(segment.offset)
    } else {
        segment.offset
    };
    let start = clip.source_in_us + base;
    let stream = Stream::new(files.pcm(uri, start)?, RATE as u32);
    let skip = frame(start - stream.origin_us()).max(0) as usize * 2;
    Ok(if retimed {
        let integral = integral(curve, segment.offset, base);
        Input::Retimed(Retimer::new(stream, skip, integral, clip.preserve_pitch))
    } else {
        Input::Direct(Direct::new(stream, skip, duration))
    })
}

fn integral(curve: SpeedCurve, offset_us: Us, base_us: Us) -> Integral {
    Box::new(move |frames| {
        let at_us = (frames as f64 * 1e6 / RATE as f64).round() as Us;
        (curve.source_at(offset_us + at_us) - base_us) as f64 * RATE as f64 / 1e6
    })
}
