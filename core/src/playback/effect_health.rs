use crate::model::Clip;
use crate::render::effects::builtin_effects;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

struct ClipFault {
    clip: Clip,
    stages: BTreeMap<String, String>,
}

static FAULTS: Mutex<BTreeMap<String, ClipFault>> = Mutex::new(BTreeMap::new());

pub fn unavailable_effects(
    clip: &Clip,
    fallback_active: bool,
    adjustment_layers_above: &[Clip],
) -> Vec<&'static str> {
    if !fallback_active {
        return Vec::new();
    }
    let covered: Vec<&Clip> = std::iter::once(clip)
        .chain(adjustment_layers_above)
        .collect();
    builtin_effects()
        .into_iter()
        .filter(|effect| covered.iter().any(|&layer| (effect.in_use)(layer)))
        .map(|effect| effect.id)
        .collect()
}

pub fn record_fault(clip: &Clip, stage: &str, message: Option<&str>, kind: &str) -> Option<String> {
    let mut faults = lock_faults();
    let fault = fresh_entry(&mut faults, clip);
    if fault.stages.contains_key(stage) {
        return None;
    }
    let reason = fault_reason(message, kind);
    fault.stages.insert(stage.to_owned(), reason.clone());
    Some(reason)
}

pub fn faulted_stages(clip: &Clip) -> Vec<String> {
    let mut faults = lock_faults();
    live(&mut faults, clip).map_or_else(Vec::new, |fault| fault.stages.keys().cloned().collect())
}

pub fn is_faulted(clip: &Clip) -> bool {
    let mut faults = lock_faults();
    live(&mut faults, clip).is_some()
}

fn lock_faults() -> MutexGuard<'static, BTreeMap<String, ClipFault>> {
    FAULTS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn fresh_entry<'a>(faults: &'a mut BTreeMap<String, ClipFault>, clip: &Clip) -> &'a mut ClipFault {
    let entry = faults
        .entry(clip.id.clone())
        .or_insert_with(|| ClipFault::new(clip));
    if entry.clip != *clip {
        *entry = ClipFault::new(clip);
    }
    entry
}

fn live<'a>(faults: &'a mut BTreeMap<String, ClipFault>, clip: &Clip) -> Option<&'a ClipFault> {
    if faults
        .get(&clip.id)
        .is_some_and(|fault| fault.clip != *clip)
    {
        faults.remove(&clip.id);
    }
    faults.get(&clip.id)
}

impl ClipFault {
    fn new(clip: &Clip) -> Self {
        Self {
            clip: clip.clone(),
            stages: BTreeMap::new(),
        }
    }
}

fn fault_reason(message: Option<&str>, kind: &str) -> String {
    message
        .filter(|text| !text.trim().is_empty())
        .unwrap_or(kind)
        .to_owned()
}

pub enum Outcome<T> {
    Applied(T),
    Disabled,
    Failed,
}

pub fn isolate<T>(clip: &Clip, id: &str, draw: impl FnOnce() -> Result<T, String>) -> Outcome<T> {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    if live(&mut lock_faults(), clip).is_some_and(|fault| fault.stages.contains_key(id)) {
        return Outcome::Disabled;
    }
    let reason = match catch_unwind(AssertUnwindSafe(draw)) {
        Ok(Ok(result)) => return Outcome::Applied(result),
        Ok(Err(message)) => message,
        Err(_) => format!("Effect {id} panicked"),
    };
    record_fault(clip, id, Some(&reason), "OpenGL ES effect");
    Outcome::Failed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panicking_pass_disables_only_that_pass_on_that_clip() {
        let mut clip = Clip {
            id: "panic-first".into(),
            ..Clip::default()
        };
        let failed = isolate::<()>(&clip, "grade", || panic!("broken grade"));
        assert!(matches!(failed, Outcome::Failed));
        assert!(matches!(
            isolate(&clip, "grade", || Ok(1)),
            Outcome::Disabled
        ));
        assert!(matches!(
            isolate(&clip, "curve", || Ok(2)),
            Outcome::Applied(2)
        ));
        clip.id = "panic-second".into();
        assert!(matches!(
            isolate(&clip, "grade", || Ok(3)),
            Outcome::Applied(3)
        ));
    }
}
