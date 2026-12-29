use crate::audio::mixdown::Files;
use crate::media::decode::stream::Source;
use crate::media::ndk::open_pcm;
use crate::model::Us;
use std::collections::HashMap;

pub(super) struct OpenFiles(pub(super) HashMap<String, (i32, i64, i64)>);

impl Files for OpenFiles {
    fn pcm(&self, uri: &str, start_us: Us) -> Result<Box<dyn Source + Send>, String> {
        let &(fd, offset, length) = self
            .0
            .get(uri)
            .ok_or_else(|| format!("The audio source {uri} was not opened"))?;
        open_pcm(fd, offset, length, start_us)
    }
}
