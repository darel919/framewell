use super::Route;
use crate::model::Sequence;
use crate::reference::timeline::selection::reference_tone;

const TONE_NEEDS_NATIVE: &str = "The 1 kHz reference tone needs the native audio route, which this export does not use. Choose a native video preset, or turn off the reference tone.";

pub(super) fn require_native_tone(route: Route, sequence: &Sequence) -> Route {
    let carries_tone = sequence
        .tracks
        .iter()
        .flat_map(|track| track.clips.iter())
        .any(|clip| clip.enabled && reference_tone(clip));
    if route.unavailable || route.native_audio || !carries_tone {
        route
    } else {
        route.hold(TONE_NEEDS_NATIVE)
    }
}
