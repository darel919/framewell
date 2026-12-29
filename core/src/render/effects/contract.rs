use super::declaration::{Effect, Parameter};

pub fn contract_violations(effect: &Effect) -> Vec<String> {
    let mut violations = Vec::new();
    if effect.id.trim().is_empty() {
        violations.push("effect id is blank".to_string());
    }
    if effect.version < 1 {
        violations.push(format!("{}: version must be at least 1", effect.id));
    }
    if has_duplicate_ids(&effect.parameters) {
        violations.push(format!("{}: duplicate parameter id", effect.id));
    }
    for parameter in &effect.parameters {
        violations.extend(parameter_violations(effect.id, parameter));
    }
    violations
}

fn has_duplicate_ids(parameters: &[Parameter]) -> bool {
    let mut ids: Vec<&str> = parameters.iter().map(|parameter| parameter.id).collect();
    ids.sort_unstable();
    ids.windows(2).any(|pair| pair[0] == pair[1])
}

fn parameter_violations(effect_id: &str, parameter: &Parameter) -> Vec<String> {
    let owner = format!("{effect_id}.{}", parameter.id);
    let mut violations = Vec::new();
    if parameter.id.trim().is_empty() {
        violations.push(format!("{effect_id}: parameter id is blank"));
    }
    if parameter.label_key.trim().is_empty() {
        violations.push(format!("{owner}: label key is blank"));
    }
    if parameter.min > parameter.max {
        violations.push(format!("{owner}: range is empty"));
    }
    if parameter.step.is_nan() || parameter.step <= 0.0 {
        violations.push(format!("{owner}: step must be positive"));
    }
    if !(parameter.min..=parameter.max).contains(&parameter.default) {
        violations.push(format!("{owner}: default is outside the range"));
    }
    violations
}
