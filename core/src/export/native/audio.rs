use super::super::route::audio_tracks;
use super::{Host, Request};
use crate::audio::EffectChain;
use crate::compositor::fade_gain;
use crate::media::decode::stream::{Source, Stream};
use crate::media::ndk::{encode::Encoder, open_pcm};
use crate::model::{Clip, Media, Track};
use crate::reference::timeline::selection::{media_of, plays_sound};
use crate::render::audio_plan::{ShapingPlan, gains};
use std::collections::VecDeque;

const RATE: i64 = 48_000;
const BLOCK: i64 = 1024;

fn frame(us: i64) -> i64 {
    (us * RATE + 500_000).div_euclid(1_000_000)
}

fn time(index: i64) -> i64 {
    index * 1_000_000 / RATE
}

pub fn render(request: &Request, host: &dyn Host) -> Result<(), String> {
    let mut encoder = Encoder::audio(RATE as i32, &request.path)?;
    host.log_encoder(&encoder.name()?)?;
    let mut clips = clips(request)?;
    let count = frame(request.range.duration_us()).max(1);
    for start in (0..count).step_by(BLOCK as usize) {
        host.progress(start as f32 / count as f32)?;
        let end = (start + BLOCK).min(count);
        let mut mix = vec![0.0; ((end - start) * 2) as usize];
        for clip in &mut clips {
            clip.mix(host, start, end, &mut mix)?;
        }
        encoder.samples(&mix, time(start))?;
    }
    encoder.finish(false, time(count))
}

struct Segment<'a> {
    track: &'a Track,
    clip: &'a Clip,
    media: &'a Media,
    start: i64,
    end: i64,
    offset: i64,
    reader: Option<Reader>,
}

fn clips(request: &Request) -> Result<Vec<Segment<'_>>, String> {
    let range = request.range;
    let mut segments = Vec::new();
    for track in audio_tracks(&request.project)? {
        for clip in &track.clips {
            let media = media_of(&request.project, clip);
            let from = clip.start_us.max(range.start_us);
            let to = clip.end_us().min(range.end_us);
            if from < to && plays_sound(clip, media) {
                segments.push(Segment {
                    track,
                    clip,
                    media: media.ok_or("Missing audio source")?,
                    start: frame(from - range.start_us),
                    end: frame(to - range.start_us),
                    offset: from - clip.start_us,
                    reader: None,
                });
            }
        }
    }
    Ok(segments)
}

impl Segment<'_> {
    fn mix(
        &mut self,
        host: &dyn Host,
        start: i64,
        end: i64,
        mix: &mut [f32],
    ) -> Result<(), String> {
        let from = self.start.max(start);
        let to = self.end.min(end);
        if from >= to {
            return Ok(());
        }
        if self.reader.is_none() {
            self.reader = Some(Reader::open(host, self)?);
        }
        let reader = self.reader.as_mut().ok_or("Missing audio reader")?;
        let samples = &mut mix[((from - start) * 2) as usize..((to - start) * 2) as usize];
        reader.add(self.clip, samples)?;
        if to == self.end {
            self.reader = None;
        }
        Ok(())
    }
}

struct Reader {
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
    fn open(host: &dyn Host, segment: &Segment) -> Result<Self, String> {
        let (fd, offset, length) = host.open(&segment.media.uri)?;
        let clip = segment.clip;
        let start = clip.source_in_us + segment.offset;
        let stream = Stream::new(open_pcm(fd, offset, length, start)?, RATE as u32);
        let track = segment.track;
        let plan = gains(
            clip,
            track.gain_db,
            track.pan,
            clip.start_us + segment.offset,
        );
        let mut effects = clip.audio_effects.clone();
        effects.extend_from_slice(&track.effects);
        let chain = EffectChain::new(&effects, RATE as u32);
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

    fn add(&mut self, clip: &Clip, mix: &mut [f32]) -> Result<(), String> {
        let skip = std::mem::take(&mut self.latency) * 2;
        let mut samples = vec![0.0; mix.len() + skip];
        let frames = (samples.len() / 2).min((self.duration - self.position).max(0) as usize);
        self.fill(&mut samples[..frames * 2])?;
        for stereo in samples.chunks_exact_mut(2) {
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
