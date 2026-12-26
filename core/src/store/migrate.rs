use serde_json::{Map, Value, json};

use crate::model::{FIRST_SEQUENCE_ID, FORMAT_VERSION};

type Step = fn(Value) -> Value;

const STEPS: [Step; FORMAT_VERSION as usize - 1] = [
    keep_shape,
    sequences_from_timeline,
    keep_shape,
    keep_shape,
    legacy_colour,
];

const TIMELINE_FIELDS: [&str; 6] = ["fpsNum", "fpsDen", "width", "height", "tracks", "markers"];

fn legacy_colour(mut value: Value) -> Value {
    if let Some(sequences) = value.get_mut("sequences").and_then(Value::as_array_mut) {
        for sequence in sequences.iter_mut().filter_map(Value::as_object_mut) {
            sequence.entry("colourPolicy").or_insert_with(
                || json!({ "version": 1, "legacy": true, "legacyGradeDomain": true }),
            );
        }
    }
    value
}

fn keep_shape(value: Value) -> Value {
    value
}

fn sequences_from_timeline(mut value: Value) -> Value {
    let Some(fields) = value.as_object_mut() else {
        return value;
    };
    let stored = fields.remove("sequences").unwrap_or_else(|| json!([]));
    let Value::Array(stored) = stored else {
        fields.insert("sequences".into(), stored);
        return value;
    };
    let id = fields
        .remove("sequenceId")
        .unwrap_or_else(|| json!(FIRST_SEQUENCE_ID));
    let active = active_sequence(fields, id.clone());
    let mut sequences = vec![Value::Object(active)];
    sequences.extend(stored);
    fields.insert("activeSequenceId".into(), id);
    fields.insert("sequences".into(), Value::Array(sequences));
    value
}

fn active_sequence(fields: &mut Map<String, Value>, id: Value) -> Map<String, Value> {
    let mut sequence = Map::new();
    sequence.insert("id".into(), id);
    sequence.insert(
        "name".into(),
        fields
            .remove("sequenceName")
            .unwrap_or_else(|| json!("Sequence 1")),
    );
    for key in TIMELINE_FIELDS {
        if let Some(field) = fields.remove(key) {
            sequence.insert(key.into(), field);
        }
    }
    sequence
}

pub fn migrate(value: Value, from: u32) -> Value {
    if from >= FORMAT_VERSION {
        return value;
    }
    let mut migrated = migrate_through(value, from, &STEPS);
    if let Some(fields) = migrated.as_object_mut() {
        fields.insert("formatVersion".into(), json!(FORMAT_VERSION));
    }
    migrated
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
