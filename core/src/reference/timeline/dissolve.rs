use crate::model::{Clip, ClipKind, Track, TransitionKind, Us};

pub fn dissolve_end_us(incoming: &Clip) -> Option<Us> {
    let transition = incoming.transition_in.as_ref()?;
    (incoming.enabled && transition.kind == TransitionKind::CrossDissolve).then(|| {
        incoming
            .start_us
            .saturating_add(transition.duration_us)
            .min(incoming.end_us())
    })
}

pub fn outgoing_of(track: &Track, incoming: &Clip) -> Option<usize> {
    dissolve_end_us(incoming)?;
    track.clips.iter().position(|clip| {
        clip.enabled
            && matches!(clip.kind, ClipKind::Media | ClipKind::Generator)
            && clip.end_us() == incoming.start_us
    })
}
