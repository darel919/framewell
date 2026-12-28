mod blend;
#[cfg(target_os = "android")]
mod managed;
pub(crate) mod still;

use crate::media::ndk;
use crate::model::Us;
use crate::render::software::plan::SourceNeed;
use std::collections::HashMap;

pub trait Origin {
    fn open(&self, uri: &str) -> Result<(i32, i64, i64), String>;
    #[cfg(not(target_os = "android"))]
    fn still(&self, uri: &str, size: (usize, usize)) -> Result<Vec<i32>, String>;
    fn still_head(&self, _uri: &str) -> Result<Vec<u8>, String> {
        Err("The still header is unavailable".to_owned())
    }
    #[cfg(target_os = "android")]
    fn still_rgba_f16(
        &self,
        uri: &str,
        size: (usize, usize),
        space: crate::color::still::StillSpace,
        base_layer: bool,
    ) -> Result<Vec<i16>, String>;
}

pub trait Stream {
    fn argb(
        &mut self,
        time_us: Us,
        size: (usize, usize),
        reversed: bool,
    ) -> Result<Vec<i32>, String>;
}

struct Slot {
    stream: Box<dyn Stream + Send>,
    used: bool,
}

#[derive(Default)]
pub struct Sources {
    slots: HashMap<String, Slot>,
    #[cfg(target_os = "android")]
    managed: managed::Managed,
}

impl Sources {
    pub fn pixels<'a>(
        &mut self,
        origin: &dyn Origin,
        needs: impl IntoIterator<Item = &'a SourceNeed>,
    ) -> Result<Vec<i32>, String> {
        #[cfg(target_os = "android")]
        {
            self.managed = managed::Managed::default();
        }
        let mut pixels = Vec::new();
        for need in needs {
            let picture = self.picture(origin, need)?;
            let expected = need.width * need.height;
            if picture.len() != expected {
                return Err(format!(
                    "source {} gave {} pixels, expected {expected}",
                    need.media_id,
                    picture.len()
                ));
            }
            pixels.extend(picture);
        }
        self.slots.retain(|_, slot| std::mem::take(&mut slot.used));
        Ok(pixels)
    }

    pub fn release(&mut self) {
        *self = Self::default();
    }

    #[cfg(target_os = "android")]
    pub(crate) fn frames<'a>(
        &mut self,
        origin: &dyn Origin,
        needs: impl IntoIterator<Item = &'a SourceNeed>,
    ) -> Result<Vec<crate::compositor::Frame>, String> {
        self.slots.clear();
        self.managed.frames(origin, needs)
    }

    fn picture(&mut self, origin: &dyn Origin, need: &SourceNeed) -> Result<Vec<i32>, String> {
        let key = slot_key(need);
        if !self.slots.contains_key(&key) {
            let stream = open(origin, need)?;
            self.slots.insert(key.clone(), Slot { stream, used: true });
        }
        let slot = self.slots.get_mut(&key).ok_or("Preview source is closed")?;
        slot.used = true;
        match need.blend {
            Some(timed) => blend::argb(slot.stream.as_mut(), need, timed),
            None => slot
                .stream
                .argb(need.source_us, (need.width, need.height), need.reversed),
        }
    }
}

fn slot_key(need: &SourceNeed) -> String {
    if need.still {
        format!("{}#{}x{}", need.location, need.width, need.height)
    } else {
        format!(
            "{}|{:?}|{:?}|{:?}|{:?}|{}",
            need.location,
            need.source_revision,
            need.video_track_index,
            need.hdr,
            need.signal,
            need.reversed
        )
    }
}

fn open(origin: &dyn Origin, need: &SourceNeed) -> Result<Box<dyn Stream + Send>, String> {
    if need.still {
        #[cfg(target_os = "android")]
        return Err("Still sources require colour-managed frame decoding".into());
        #[cfg(not(target_os = "android"))]
        {
            let pixels = origin.still(&need.location, (need.width, need.height))?;
            return Ok(Box::new(still::Still::new(&need.media_id, pixels)));
        }
    }
    ndk::open_video(
        origin.open(&need.location)?,
        need.video_track_index
            .ok_or_else(|| format!("{} has no selected source video track", need.media_id))?,
        need.source_us,
        need.hdr,
        need.reversed,
        need.signal,
    )
}
