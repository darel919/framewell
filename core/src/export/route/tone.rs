use super::Route;
use super::hold::RouteProblem;
use crate::model::Sequence;
use crate::reference::timeline::selection::reference_tone;

pub(super) fn require_native_tone(route: Route, sequence: &Sequence) -> Route {
    let carries_tone = sequence
        .tracks
        .iter()
        .flat_map(|track| track.clips.iter())
        .any(|clip| clip.enabled && reference_tone(clip));
    if route.unavailable || route.native_audio || !carries_tone {
        route
    } else {
        route.hold(RouteProblem::ReferenceToneNeedsNative, None)
    }
}
