use crate::media::ndk::surface_video::{Decoder, Picture};
use crate::monitor::HdrTransfer;
use crate::render::fault::Session;
use crate::render::gles::{FramePlan, Input};
use crate::render::software::plan::SourceNeed;
use crate::render::sources::Origin;
use crate::render::surface_policy::use_surface;
use crate::render::vulkan::Renderer;
use crate::trace;
use std::cell::RefCell;
use std::mem::ManuallyDrop;

thread_local! {
    static RETIRED: RefCell<Option<ManuallyDrop<Box<Renderer>>>> = const { RefCell::new(None) };
}

#[derive(Default)]
pub(super) struct Hardware {
    source: Option<(SourceKey, Option<Decoder>)>,
    ineligible: bool,
    copy_warning: bool,
}

type SourceKey = (
    String,
    Option<u64>,
    Option<u32>,
    Option<crate::color::hdr::Hdr>,
);

impl Hardware {
    pub fn take_copy_warning(&mut self) -> bool {
        std::mem::take(&mut self.copy_warning)
    }

    pub fn draw(
        &mut self,
        renderer: &mut Option<Box<Renderer>>,
        plan: &FramePlan,
        origin: &dyn Origin,
        session: &mut Session,
        transfer: Option<HdrTransfer>,
        requested: bool,
    ) -> Result<Option<bool>, String> {
        reap();
        let active = renderer.as_deref_mut().ok_or("preview.closed")?;
        if !active.can_import_decoder() {
            self.source = None;
            return Ok(None);
        }
        let Some(need) = eligible(plan, requested) else {
            self.source = None;
            if !std::mem::replace(&mut self.ineligible, true) {
                self.copy_warning = true;
                trace::decode_fallback("preview.hardwareLayer");
            }
            return Ok(None);
        };
        self.ineligible = false;
        let key = (
            need.location.clone(),
            need.source_revision,
            need.video_track_index,
            need.hdr,
        );
        let result = self.picture(origin, need, &key).and_then(|picture| {
            picture
                .map(|picture| active.draw_surface(plan, picture, session, transfer))
                .transpose()
        });
        match result {
            Ok(Some(fault)) => {
                trace::hardware_decode();
                Ok(Some(fault))
            }
            Ok(None) => Ok(None),
            Err(reason) => {
                self.copy_warning = true;
                trace::decode_fallback(&reason);
                self.source = Some((key, None));
                recover(renderer, plan)?;
                Ok(None)
            }
        }
    }

    fn picture(
        &mut self,
        origin: &dyn Origin,
        need: &SourceNeed,
        key: &SourceKey,
    ) -> Result<Option<Picture>, String> {
        let slot = match &mut self.source {
            Some((previous, decoder)) if previous == key => decoder,
            other => &mut other.insert((key.clone(), Some(open(origin, need)?))).1,
        };
        if let Some(decoder) = slot
            && decoder.needs_reopen(need.source_us)
        {
            *slot = None;
            *slot = Some(open(origin, need)?);
        }
        slot.as_mut()
            .map(|decoder| decoder.picture(need.source_us))
            .transpose()
    }
}

fn recover(renderer: &mut Option<Box<Renderer>>, plan: &FramePlan) -> Result<(), String> {
    if renderer
        .as_ref()
        .is_some_and(|active| active.pending_decoder())
    {
        if let Some(mut active) = renderer.take() {
            active.stop_presentation();
            RETIRED.set(Some(ManuallyDrop::new(active)));
        }
    } else if renderer
        .as_ref()
        .is_some_and(|active| active.decoder_device_lost())
    {
        *renderer = None;
    }
    if renderer.is_none() {
        *renderer = Some(Box::new(Renderer::open(
            (plan.output.width, plan.output.height),
            false,
        )?));
    }
    Ok(())
}

fn eligible<'a>(plan: &'a FramePlan<'_>, managed: bool) -> Option<&'a SourceNeed> {
    let [layer] = plan.layers.as_slice() else {
        return None;
    };
    match &layer.input {
        Input::Picture(need)
            if need.signal == Default::default()
                && use_surface(
                    true,
                    managed,
                    need.still,
                    need.reversed,
                    need.blend.is_some(),
                ) =>
        {
            Some(need)
        }
        _ => None,
    }
}

fn open(origin: &dyn Origin, need: &SourceNeed) -> Result<Decoder, String> {
    let track_index = need
        .video_track_index
        .ok_or_else(|| format!("{} has no selected source video track", need.media_id))?;
    Decoder::open(
        origin.open(&need.location)?,
        track_index as usize,
        need.source_us,
        need.hdr,
    )
}

pub(super) fn reap() {
    RETIRED.with_borrow_mut(|retired| {
        if retired
            .as_mut()
            .is_some_and(|renderer| renderer.poll_decoder())
            && let Some(renderer) = retired.take()
        {
            drop(ManuallyDrop::into_inner(renderer));
        }
    });
}
