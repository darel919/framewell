use std::collections::BTreeMap;

use super::{Clip, Transition, TransitionKind, Us};

impl Clip {
    pub fn unified_transitions(&self) -> Vec<Transition> {
        fade_edge(self.fade_in_us, false)
            .into_iter()
            .chain(self.transition_in.clone())
            .chain(self.transition_out.clone().map(|transition| Transition {
                outgoing: true,
                ..transition
            }))
            .chain(fade_edge(self.fade_out_us, true))
            .collect()
    }
}

fn fade_edge(duration_us: Us, outgoing: bool) -> Option<Transition> {
    (duration_us > 0).then_some(Transition {
        kind: TransitionKind::FadeFromBlack,
        duration_us,
        outgoing,
        parameters: BTreeMap::new(),
    })
}
