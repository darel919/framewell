use crate::model::{
    DYNAMIC_HDR, DynamicHdr, HeldValue, LUT_COLOUR_SPACE, LUT_KIND, LutColourSpace, LutKind,
    Project, SOURCE_PROFILE, SourceProfile,
};
use serde::de::DeserializeOwned;
use serde_json::Value;

type Accepts = fn(&Value) -> bool;

const CLIP_FIELDS: [(&str, Accepts); 3] = [
    (SOURCE_PROFILE, accepts::<SourceProfile>),
    (LUT_KIND, accepts::<LutKind>),
    (LUT_COLOUR_SPACE, accepts::<LutColourSpace>),
];

fn accepts<T: DeserializeOwned>(value: &Value) -> bool {
    T::deserialize(value).is_ok()
}

pub(super) fn extract(value: &mut Value) -> Vec<HeldValue> {
    let mut held = Vec::new();
    for clip in clip_objects(value) {
        let owner = id_of(clip);
        for (field, check) in CLIP_FIELDS {
            take_unknown(clip, &owner, field, check, &mut held);
        }
    }
    for media in media_objects(value) {
        let owner = id_of(media);
        if let Some(evidence) = media.get_mut("colourEvidence") {
            take_unknown(
                evidence,
                &owner,
                DYNAMIC_HDR,
                accepts::<Option<DynamicHdr>>,
                &mut held,
            );
        }
    }
    held
}

pub(super) fn restore(value: &mut Value, project: &Project) {
    for entry in project.held.iter().filter(|entry| project.is_held(entry)) {
        let Some(target) = target_mut(value, entry) else {
            continue;
        };
        if let Some(fields) = target.as_object_mut() {
            fields.insert(entry.field.clone(), raw_value(&entry.raw));
        }
    }
}

fn raw_value(raw: &str) -> Value {
    serde_json::from_str(raw).unwrap_or_else(|_| Value::String(raw.to_owned()))
}

fn take_unknown(
    object: &mut Value,
    owner: &str,
    field: &str,
    check: Accepts,
    held: &mut Vec<HeldValue>,
) {
    let Some(raw) = object.get(field).filter(|&raw| !check(raw)).cloned() else {
        return;
    };
    if let Some(fields) = object.as_object_mut() {
        fields.remove(field);
    }
    held.push(HeldValue {
        owner: owner.to_owned(),
        field: field.to_owned(),
        raw: raw.to_string(),
    });
}

fn target_mut<'a>(value: &'a mut Value, entry: &HeldValue) -> Option<&'a mut Value> {
    if entry.field == DYNAMIC_HDR {
        let media = media_objects(value)
            .into_iter()
            .find(|media| id_of(media) == entry.owner)?;
        media.get_mut("colourEvidence")
    } else {
        clip_objects(value)
            .into_iter()
            .find(|clip| id_of(clip) == entry.owner)
    }
}

fn clip_objects(value: &mut Value) -> Vec<&mut Value> {
    let mut clips = Vec::new();
    for sequence in array_mut(value, "sequences") {
        for track in array_mut(sequence, "tracks") {
            clips.extend(array_mut(track, "clips"));
        }
    }
    clips
}

fn media_objects(value: &mut Value) -> Vec<&mut Value> {
    array_mut(value, "media").collect()
}

fn array_mut<'a>(value: &'a mut Value, key: &str) -> impl Iterator<Item = &'a mut Value> {
    value
        .get_mut(key)
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
}

fn id_of(object: &Value) -> String {
    object
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn future_project() -> Value {
        json!({
            "id": "p",
            "sequences": [{
                "id": "sequence-main",
                "tracks": [{
                    "id": "track-1",
                    "clips": [{
                        "id": "clip-1",
                        "mediaId": "media-1",
                        "sourceProfile": "appleLog3",
                        "lutKind": "mystery",
                        "lutColourSpace": "bt2100Future"
                    }]
                }]
            }],
            "media": [{
                "id": "media-1",
                "colourEvidence": { "dynamicHdr": "futureHdr" }
            }]
        })
    }

    fn decode(mut value: Value) -> Project {
        let held = extract(&mut value);
        let mut project: Project = serde_json::from_value(value).expect("project decodes");
        project.held = held;
        project
    }

    #[test]
    fn unknown_values_decode_held_and_are_restored_unchanged_on_save() {
        let project = decode(future_project());

        assert_eq!(project.held.len(), 4);
        assert_eq!(
            project.sequences[0].tracks[0].clips[0].source_profile,
            SourceProfile::Auto
        );
        assert!(
            project
                .held_on(&project.sequences[0].tracks[0].clips[0])
                .is_some()
        );

        let mut saved = serde_json::to_value(&project).expect("project encodes");
        restore(&mut saved, &project);
        let clip = &saved["sequences"][0]["tracks"][0]["clips"][0];
        assert_eq!(clip["sourceProfile"], "appleLog3");
        assert_eq!(clip["lutKind"], "mystery");
        assert_eq!(
            saved["media"][0]["colourEvidence"]["dynamicHdr"],
            "futureHdr"
        );
    }

    #[test]
    fn a_held_value_is_released_once_its_field_is_set() {
        let mut project = decode(future_project());
        project.sequences[0].tracks[0].clips[0].source_profile = SourceProfile::Pq;
        project.prune_held();

        assert!(
            project
                .held
                .iter()
                .all(|entry| entry.field != SOURCE_PROFILE)
        );
        assert_eq!(project.held.len(), 3);
    }
}
