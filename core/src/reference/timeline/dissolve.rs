use crate::model::{Clip, ClipKind, Track, TransitionKind, Us};

pub fn dissolve_end_us(incoming: &Clip) -> Option<Us> {
    let transition = incoming.transition_in.as_ref()?;
    (transition.kind == TransitionKind::CrossDissolve)
        .then(|| incoming.start_us + transition.duration_us)
}

pub fn outgoing_of(track: &Track, incoming: &Clip) -> Option<usize> {
    dissolve_end_us(incoming)?;
    track
        .clips
        .iter()
        .position(|clip| clip.kind != ClipKind::Adjustment && clip.end_us() == incoming.start_us)
}
