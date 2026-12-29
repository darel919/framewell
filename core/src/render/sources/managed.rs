use super::Origin;
use crate::color::hdr::Hdr;
use crate::compositor::{Frame, blend_pair};
use crate::media::ndk::video::Decoder;
use crate::model::{ColourSignal, ColourStandard, ColourTags, ColourTransfer, Us};
use crate::render::software::plan::SourceNeed;
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Managed {
    videos: HashMap<VideoKey, Video>,
    still: Option<(StillKey, Frame)>,
}

type VideoKey = (
    String,
    Option<u64>,
    Option<u32>,
    Option<Hdr>,
    ColourSignal,
    bool,
);
type StillKey = (String, Option<u64>, usize, usize);

struct Video {
    decoder: Decoder,
    used: bool,
}

impl Managed {
    pub(super) fn frames<'a>(
        &mut self,
        origin: &dyn Origin,
        needs: impl IntoIterator<Item = &'a SourceNeed>,
    ) -> Result<Vec<Frame>, String> {
        self.videos
            .values_mut()
            .for_each(|video| video.used = false);
        let frames = needs
            .into_iter()
            .map(|need| self.picture(origin, need))
            .collect();
        self.videos.retain(|_, video| video.used);
        frames
    }

    fn picture(&mut self, origin: &dyn Origin, need: &SourceNeed) -> Result<Frame, String> {
        if need.still {
            return self.still(origin, need);
        }
        let key = (
            need.location.clone(),
            need.source_revision,
            need.video_track_index,
            need.hdr,
            need.signal,
            need.reversed,
        );
        let video = match self.videos.entry(key) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => entry.insert(Video {
                decoder: open(origin, need)?,
                used: false,
            }),
        };
        video.used = true;
        match need.blend {
            Some(blend) => {
                let lower = video.frame(need, blend.lower_us)?;
                let upper = video.frame(need, blend.upper_us)?;
                let key = format!(
                    "decoded|{}|{:?}|{:?}|{:?}|{}|{}|{}x{}",
                    need.location,
                    need.source_revision,
                    need.hdr,
                    need.signal,
                    blend.lower_us,
                    blend.upper_us,
                    need.width,
                    need.height
                );
                blend_pair(&key, &lower, &upper, blend.weight)
            }
            None => video.frame(need, need.source_us),
        }
    }

    fn still(&mut self, origin: &dyn Origin, need: &SourceNeed) -> Result<Frame, String> {
        let key = (
            need.location.clone(),
            need.source_revision,
            need.width,
            need.height,
        );
        if let Some((cached, frame)) = &self.still
            && *cached == key
        {
            return Ok(frame.clone());
        }
        let report = super::still::report(origin, &need.location);
        let frame = super::still::decode(origin, need, &report)?;
        self.still = Some((key, frame.clone()));
        Ok(frame)
    }
}

impl Video {
    fn frame(&mut self, need: &SourceNeed, time: Us) -> Result<Frame, String> {
        let colour = match need.hdr {
            Some(Hdr::Pq) => ColourTags {
                standard: ColourStandard::Bt2020,
                transfer: ColourTransfer::Pq,
            },
            Some(Hdr::Hlg) => ColourTags {
                standard: ColourStandard::Bt2020,
                transfer: ColourTransfer::Hlg,
            },
            None => ColourTags {
                standard: ColourStandard::Bt709,
                transfer: ColourTransfer::Sdr,
            },
        };
        let size = Some((need.width, need.height));
        let picture = if need.reversed {
            self.decoder.reversed_picture(time, size)
        } else {
            self.decoder.picture(time, size)
        }
        .map_err(|reason| format!("{}: {reason}", need.media_id))?;
        Ok(picture.with_colour(Some(colour)))
    }
}

fn open(origin: &dyn Origin, need: &SourceNeed) -> Result<Decoder, String> {
    let file = origin.open(&need.location)?;
    let track_index = need
        .video_track_index
        .ok_or_else(|| format!("{} has no selected source video track", need.media_id))?;
    Decoder::open_interpreted(
        file,
        track_index as usize,
        need.source_us,
        need.hdr,
        need.signal,
    )
    .map_err(|reason| format!("{}: {reason}", need.media_id))
}
