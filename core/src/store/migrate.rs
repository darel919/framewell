use serde_json::Value;

use crate::model::FORMAT_VERSION;

type Step = fn(Value) -> Value;

const STEPS: [Step; FORMAT_VERSION as usize - 1] = [keep_shape];

fn keep_shape(value: Value) -> Value {
    value
}

pub fn migrate(value: Value, from: u32) -> Value {
    migrate_through(value, from, &STEPS)
}

fn migrate_through(value: Value, from: u32, steps: &[Step]) -> Value {
    steps
        .iter()
        .skip(from.saturating_sub(1) as usize)
        .fold(value, |value, step| step(value))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn rename_title_to_name(mut value: Value) -> Value {
        if let Some(title) = value
            .as_object_mut()
            .and_then(|fields| fields.remove("title"))
        {
            value["name"] = title;
        }
        value
    }

    #[test]
    fn older_fixture_is_upgraded_through_the_step_table() {
        let older = json!({ "title": "Trip", "markers": [] });
        let steps: [Step; 1] = [rename_title_to_name];

        let migrated = migrate_through(older, 1, &steps);

        assert_eq!(migrated, json!({ "name": "Trip", "markers": [] }));
    }
}
