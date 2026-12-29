use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Route {
    Npu,
    Gpu,
    Cpu,
}

const ORDER: [Route; 3] = [Route::Npu, Route::Gpu, Route::Cpu];

impl Route {
    pub fn tag(self) -> &'static str {
        match self {
            Route::Npu => "NPU",
            Route::Gpu => "GPU",
            Route::Cpu => "CPU",
        }
    }
}

#[derive(Deserialize)]
pub enum Outcome {
    Skipped,
    Loaded,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Attempt {
    route: Route,
    outcome: Outcome,
    reason: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Skipped {
    route: Route,
    reason: String,
}

#[derive(Serialize)]
enum Action {
    Probe,
    Selected,
    Failed,
}

#[derive(Serialize)]
pub struct Step {
    action: Action,
    route: Option<Route>,
    skipped: Vec<Skipped>,
}

impl Step {
    fn probe(route: Route) -> Self {
        Self {
            action: Action::Probe,
            route: Some(route),
            skipped: Vec::new(),
        }
    }

    fn selected(route: Route, skipped: Vec<Skipped>) -> Self {
        Self {
            action: Action::Selected,
            route: Some(route),
            skipped,
        }
    }

    fn failed(skipped: Vec<Skipped>) -> Self {
        Self {
            action: Action::Failed,
            route: None,
            skipped,
        }
    }
}

pub fn next_step(attempts: &[Attempt]) -> Result<Step, String> {
    if !follows_order(attempts) {
        return Err("route attempts must follow the order NPU, GPU, CPU".to_owned());
    }
    let mut skipped = Vec::new();
    for attempt in attempts {
        match attempt.outcome {
            Outcome::Loaded => return Ok(Step::selected(attempt.route, skipped)),
            Outcome::Skipped => skipped.push(Skipped {
                route: attempt.route,
                reason: attempt.reason.clone(),
            }),
        }
    }
    Ok(match ORDER.get(attempts.len()) {
        Some(&route) => Step::probe(route),
        None => Step::failed(skipped),
    })
}

fn follows_order(attempts: &[Attempt]) -> bool {
    attempts.len() <= ORDER.len()
        && attempts
            .iter()
            .zip(ORDER)
            .all(|(attempt, route)| attempt.route == route)
}
