use super::super::Renderer;
use crate::compositor::Domain;
use crate::model::Transform;
use crate::render::fault::Session;
use crate::render::gles::android::composition::{Backend, Stack, video_contributor};
use crate::render::gles::android::uniforms::Params;
use crate::render::gles::{FramePlan, Input};

pub fn compose(
    renderer: &mut Renderer,
    plan: &FramePlan,
    session: &mut Session,
) -> Result<(usize, bool), String> {
    let ([layer], Some(sample)) = (plan.layers.as_slice(), renderer.surface_sample.as_ref()) else {
        return Err("renderer.unsupported: Hardware decode requires a single video layer".into());
    };
    let Input::Picture(need) = &layer.input else {
        return Err("renderer.missing: Missing hardware video source".into());
    };
    if !(1..=16384).contains(&need.width) || !(1..=16384).contains(&need.height) {
        return Err(
            "renderer.limit: Hardware source sampling dimensions exceed engine limits".into(),
        );
    }
    let contributor = video_contributor(layer, Some(sample.picture.signal.tags));
    if matches!(plan.output.domain, Domain::Mastered(_))
        && contributor.is_hdr()
        && need.hdr.is_none()
    {
        return Err(
            "renderer.hdr: The HDR input interpretation requires confirmed high-precision video decoding".into(),
        );
    }
    let params = Params {
        clip: layer.clip,
        output: plan.output,
        source: (need.width, need.height),
        adjustment: false,
        native_rgba: true,
        contributor,
        transform: Transform::default(),
    };
    let mut stack = Stack::default();
    renderer.layer(params, None, &mut stack, plan.effects, session)?;
    Ok(stack.outcome())
}
