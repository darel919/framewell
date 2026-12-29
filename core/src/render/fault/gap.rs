use super::vocabulary::Cause;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StageGap {
    pub stage: &'static str,
    pub cause: Cause,
}

pub fn stage_gaps(
    intended: &[&'static str],
    scheduled: &[&str],
    completed: &[&str],
) -> Vec<StageGap> {
    intended
        .iter()
        .filter_map(|&stage| classify(stage, scheduled, completed))
        .collect()
}

fn classify(stage: &'static str, scheduled: &[&str], completed: &[&str]) -> Option<StageGap> {
    let cause = if !scheduled.contains(&stage) {
        Cause::NotScheduled
    } else if !completed.contains(&stage) {
        Cause::NotDrawn
    } else {
        return None;
    };
    Some(StageGap { stage, cause })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scheduled_stage_missing_from_the_draws_is_a_gap() {
        let gaps = stage_gaps(&["grade", "mask"], &["grade", "mask"], &["mask"]);
        assert_eq!(
            gaps,
            vec![StageGap {
                stage: "grade",
                cause: Cause::NotDrawn,
            }]
        );
    }

    #[test]
    fn an_intended_stage_that_was_never_scheduled_is_a_gap() {
        let gaps = stage_gaps(&["grade"], &[], &[]);
        assert_eq!(
            gaps,
            vec![StageGap {
                stage: "grade",
                cause: Cause::NotScheduled,
            }]
        );
    }
}
