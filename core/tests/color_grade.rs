use framewell_core::model::{AutoCorrection, ColorGrade};

#[test]
fn auto_correction_round_trips() {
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
