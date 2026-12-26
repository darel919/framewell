use framewell_core::model::{AutoCorrection, ColorGrade};
use serde_json::{Value, json};

#[test]
fn auto_correction_round_trips_and_legacy_grades_load_with_null() {
    let legacy: ColorGrade =
        serde_json::from_value(json!({ "lift": [0.1, 0.1, 0.1] })).expect("legacy grade decodes");
    assert_eq!(legacy.auto, None);
    assert_eq!(
        serde_json::to_value(&legacy).expect("legacy grade encodes")["auto"],
        Value::Null
    );

    let grade = ColorGrade {
        lift: [0.1, 0.0, 0.0],
        auto: Some(AutoCorrection {
            lift: [0.2, 0.0, 0.0],
            gamma: [1.1, 1.0, 1.0],
            gain: [0.9, 1.0, 1.0],
        }),
        ..ColorGrade::default()
    };
    let text = serde_json::to_string(&grade).expect("grade encodes");
    let decoded: ColorGrade = serde_json::from_str(&text).expect("grade decodes");
    assert_eq!(decoded, grade);
}
