mod cache;
mod model;
mod pixels;

#[cfg(target_os = "android")]
pub(crate) use cache::{Writer, configure};
#[cfg(target_os = "android")]
pub(crate) use pixels::{ChannelOrder, input_order, model_input};

use crate::compositor::Frame;
use crate::model::{
    BackgroundMatte, Clip, ColourStandard, ColourTransfer, Media, MediaKind, Project, Us,
};
use crate::reference::timeline::selection::{TrackList, media_of, track_list};
use crate::render::hdr_display::window_clips;
use serde::Deserialize;
use serde_json::{Value, json};

const STEP_US: Us = 80_000;
const MAX_DURATION_US: Us = 300_000_000;
#[cfg(any(test, target_os = "android"))]
pub(crate) const MODEL_SIDE: usize = 256;
pub(crate) const MASK_SIDE: usize = 128;
const MASK_PIXELS: usize = MASK_SIDE * MASK_SIDE;
pub const STAGE: &str = "backgroundMatte";
const UNAVAILABLE: &str = "Background masks are unavailable. Generate them again in the clip inspector or remove the effect.";

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Request {
    ModelStatus {
        directory: String,
    },
    VerifyModel {
        path: String,
    },
    Status {
        media: Box<Media>,
        matte: Option<BackgroundMatte>,
    },
}

pub fn call(request: Value) -> Result<Value, String> {
    let request = serde_json::from_value(request).map_err(|error| error.to_string())?;
    match request {
        Request::ModelStatus { directory } => Ok(model::status(directory.as_ref())),
        Request::VerifyModel { path } => {
            model::verify(path.as_ref())?;
            Ok(Value::Null)
        }
        Request::Status { media, matte } => Ok(json!({
            "eligible": sample_count(&media).is_ok(),
            "ready": matte.is_some_and(|matte| open(&media, &matte).is_ok()),
        })),
    }
}

pub fn sample_count(media: &Media) -> Result<usize, String> {
    let sdr = media.colour.is_some_and(|colour| {
        colour.standard == ColourStandard::Bt709 && colour.transfer == ColourTransfer::Sdr
    });
    if media.kind != MediaKind::Video
        || !sdr
        || media.offline
        || media.uri.is_empty()
        || media.width == 0
        || media.height == 0
        || !(1..=MAX_DURATION_US).contains(&media.duration_us)
    {
        return Err(
            "Background matting needs an online Rec.709 SDR video up to five minutes long.".into(),
        );
    }
    Ok(((media.duration_us - 1) / STEP_US + 1) as usize)
}

pub fn source_key(media: &Media) -> String {
    crate::export::digest::of_text(
        &json!([
            "selfie-matte-v1",
            model::SHA256,
            media.uri,
            media.source_revision,
            media.size_bytes,
            media.modified_ms,
            media.edge_hash,
            media.duration_us,
            media.width,
            media.height,
            media.colour,
        ])
        .to_string(),
    )
}

pub fn validate_reference(media: &Media, matte: &BackgroundMatte) -> Result<(), String> {
    sample_count(media)?;
    if matte.source_key != source_key(media) || !cache::is_digest(&matte.mask_digest) {
        return Err(UNAVAILABLE.into());
    }
    Ok(())
}

fn open(media: &Media, matte: &BackgroundMatte) -> Result<cache::Reader, String> {
    validate_reference(media, matte).map_err(|_| UNAVAILABLE)?;
    cache::Reader::open(matte, sample_count(media)?).map_err(|_| UNAVAILABLE.into())
}

pub(crate) fn apply(
    frame: Frame,
    media: &Media,
    matte: &BackgroundMatte,
    time_us: Us,
) -> (Frame, Option<String>) {
    match load_mask(media, matte, time_us) {
        Ok(mask) => (pixels::apply(frame, &mask), None),
        Err(reason) => (frame, Some(reason)),
    }
}

fn load_mask(
    media: &Media,
    matte: &BackgroundMatte,
    time_us: Us,
) -> Result<[f32; MASK_PIXELS], String> {
    let mut reader = open(media, matte)?;
    let time = time_us.clamp(0, media.duration_us - 1);
    let index = (time / STEP_US) as usize;
    let weight = (time % STEP_US) as f32 / STEP_US as f32;
    reader
        .mask_at(index, weight)
        .map_err(|_| UNAVAILABLE.into())
}

pub fn visible_clips(project: &Project, window: Option<(Us, Us)>) -> impl Iterator<Item = &Clip> {
    project
        .sequence(&project.active_sequence_id)
        .into_iter()
        .flat_map(move |sequence| {
            track_list(project, TrackList::VisibleVideo)
                .into_iter()
                .filter_map(move |index| sequence.tracks.get(index))
                .flat_map(move |track| window_clips(track, window))
                .filter(|clip| clip.background_matte.is_some())
        })
}

pub fn has_visible(project: &Project) -> bool {
    visible_clips(project, None).next().is_some()
}

pub fn export_problem(project: &Project, window: Option<(Us, Us)>) -> Option<String> {
    visible_clips(project, window).find_map(|clip| {
        let matte = clip.background_matte.as_ref()?;
        let ready = media_of(project, clip).is_some_and(|media| open(media, matte).is_ok());
        let name = if clip.name.is_empty() {
            &clip.id
        } else {
            &clip.name
        };
        (!ready)
            .then(|| format!("{name}: {UNAVAILABLE} Start a new export after changing the clip."))
    })
}
