use serde::{Deserialize, Serialize};

const TOLERANCE_PER_MILLE: u64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct FrameRate {
    pub num: u32,
    pub den: u32,
}

impl FrameRate {
    pub fn millihz(self) -> Option<u32> {
        let den = u64::from(self.den);
        if den == 0 {
            return None;
        }
        u32::try_from(u64::from(self.num) * 1_000 / den)
            .ok()
            .filter(|&rate| rate > 0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModePlan {
    pub source_millihz: Option<u32>,
    pub target_millihz: Option<u32>,
    pub cadence: &'static str,
    pub repeats: u32,
    pub reason: &'static str,
}

impl ModePlan {
    fn unavailable(reason: &'static str) -> Self {
        Self {
            source_millihz: None,
            target_millihz: None,
            cadence: "unknown",
            repeats: 0,
            reason,
        }
    }
}

pub fn plan(
    rate: Option<FrameRate>,
    active_millihz: u32,
    offered: &[u32],
    matching: bool,
) -> ModePlan {
    let Some(source) = rate.and_then(FrameRate::millihz) else {
        return ModePlan::unavailable("noSequenceRate");
    };
    let whole = matching.then(|| whole_mode(source, offered)).flatten();
    let refresh = whole.unwrap_or(active_millihz);
    let (cadence, repeats) = cadence_at(source, refresh);
    let reason = match (matching, whole) {
        (false, _) => "activeMode",
        (true, Some(_)) => "matched",
        (true, None) => "noWholeMode",
    };
    ModePlan {
        source_millihz: Some(source),
        target_millihz: whole,
        cadence,
        repeats,
        reason,
    }
}

fn whole_mode(source: u32, offered: &[u32]) -> Option<u32> {
    offered
        .iter()
        .copied()
        .filter(|&refresh| repeats_of(source, refresh).is_some())
        .min()
}

fn repeats_of(source: u32, refresh: u32) -> Option<u32> {
    let source = u64::from(source);
    let refresh = u64::from(refresh);
    if source == 0 || refresh < source {
        return None;
    }
    let times = (refresh + source / 2) / source;
    let exact = refresh.abs_diff(times * source) * 1_000 <= source * TOLERANCE_PER_MILLE;
    exact.then(|| u32::try_from(times).ok()).flatten()
}

fn cadence_at(source: u32, refresh: u32) -> (&'static str, u32) {
    if refresh == 0 || source == 0 {
        return ("unknown", 0);
    }
    if let Some(times) = repeats_of(source, refresh) {
        return ("repeat", times);
    }
    let source = u64::from(source);
    let refresh = u64::from(refresh);
    let pulldown = (2 * refresh).abs_diff(5 * source) * 1_000 <= 5 * source * TOLERANCE_PER_MILLE;
    if pulldown {
        ("pulldown32", 0)
    } else {
        ("irregular", 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NTSC_FILM: FrameRate = FrameRate {
        num: 24_000,
        den: 1_001,
    };
    const NTSC: FrameRate = FrameRate {
        num: 30_000,
        den: 1_001,
    };

    fn fps(num: u32) -> FrameRate {
        FrameRate { num, den: 1 }
    }

    #[test]
    fn fractional_rates_are_read_in_exact_millihertz() {
        assert_eq!(NTSC_FILM.millihz(), Some(23_976));
        assert_eq!(NTSC.millihz(), Some(29_970));
        assert_eq!(FrameRate { num: 30, den: 0 }.millihz(), None);
    }

    #[test]
    fn the_active_mode_decides_cadence_and_never_switches_the_display() {
        let film = plan(Some(NTSC_FILM), 59_940, &[], false);
        assert_eq!(film.target_millihz, None);
        assert_eq!(film.cadence, "pulldown32");
        assert_eq!(film.reason, "activeMode");
        assert_eq!(plan(Some(NTSC), 59_940, &[], false).cadence, "repeat");
        assert_eq!(plan(Some(NTSC), 59_940, &[], false).repeats, 2);
        assert_eq!(plan(Some(fps(25)), 60_000, &[], false).cadence, "irregular");
    }

    #[test]
    fn the_common_editing_rates_map_to_their_cadence_at_the_active_refresh() {
        let at = |num, refresh| {
            let plan = plan(Some(fps(num)), refresh, &[], false);
            (plan.cadence, plan.repeats)
        };
        assert_eq!(at(24, 60_000), ("pulldown32", 0));
        assert_eq!(at(25, 50_000), ("repeat", 2));
        assert_eq!(at(30, 60_000), ("repeat", 2));
        assert_eq!(at(50, 100_000), ("repeat", 2));
        assert_eq!(at(60, 60_000), ("repeat", 1));
        assert_eq!(at(25, 60_000), ("irregular", 0));
    }

    #[test]
    fn matching_chooses_a_whole_multiple_of_the_sequence_rate_when_one_is_offered() {
        let plan = plan(Some(NTSC_FILM), 60_000, &[60_000, 119_880], true);
        assert_eq!(plan.target_millihz, Some(119_880));
        assert_eq!(plan.cadence, "repeat");
        assert_eq!(plan.repeats, 5);
        assert_eq!(plan.reason, "matched");
    }

    #[test]
    fn matching_keeps_the_active_mode_when_no_whole_multiple_exists() {
        let plan = plan(Some(fps(24)), 60_000, &[60_000], true);
        assert_eq!(plan.target_millihz, None);
        assert_eq!(plan.cadence, "pulldown32");
        assert_eq!(plan.reason, "noWholeMode");
    }

    #[test]
    fn a_missing_sequence_rate_is_reported_rather_than_guessed() {
        let plan = plan(None, 60_000, &[120_000], true);
        assert_eq!(plan.source_millihz, None);
        assert_eq!(plan.target_millihz, None);
        assert_eq!(plan.cadence, "unknown");
        assert_eq!(plan.reason, "noSequenceRate");
    }
}
