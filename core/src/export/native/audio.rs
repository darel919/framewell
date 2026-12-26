use super::{Host, Request};
use crate::audio::mixdown::{BLOCK, Files, Mixdown, RATE, time};
use crate::media::decode::stream::Source;
use crate::media::ndk::{encode::Encoder, open_pcm};
use crate::model::Us;

struct HostFiles<'a>(&'a dyn Host);

impl Files for HostFiles<'_> {
    fn pcm(&self, uri: &str, start_us: Us) -> Result<Box<dyn Source + Send>, String> {
        let (fd, offset, length) = self.0.open(uri)?;
        open_pcm(fd, offset, length, start_us)
    }
}

pub fn render(request: &Request, host: &dyn Host) -> Result<(), String> {
    let mut encoder = Encoder::audio(RATE as i32, &request.path)?;
    host.log_encoder(&encoder.name()?)?;
    let range = request.range;
    let mut mixdown = Mixdown::new(&request.project, range.start_us, range.end_us, &|media| {
        media.uri.clone()
    })?;
    let count = mixdown.frames();
    let files = HostFiles(host);
    for start in (0..count).step_by(BLOCK as usize) {
        host.progress(start as f32 / count as f32)?;
        let end = (start + BLOCK).min(count);
        let mut mix = vec![0.0; ((end - start) * 2) as usize];
        mixdown.mix(&files, start, end, &mut mix)?;
        encoder.samples(&mix, time(start))?;
    }
    encoder.finish(false, time(count))
}
