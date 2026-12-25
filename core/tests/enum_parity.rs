use framewell_core::model::{BlendMode, TransitionKind};
use serde::Serialize;
use std::path::Path;

const KOTLIN_MODEL: &str = "../app/src/main/java/app/framewell/model/Project.kt";
const RUST_CLIP: &str = "src/model/clip.rs";
const WIRE_NAMES: &str = "tests/fixtures/enums.json";

fn read_source(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn fixture_names(enum_name: &str) -> Vec<String> {
    let fixture: serde_json::Value =
        serde_json::from_str(&read_source(WIRE_NAMES)).expect("enums fixture parses");
    fixture[enum_name]
        .as_array()
        .unwrap_or_else(|| panic!("{enum_name} is missing from the enums fixture"))
        .iter()
        .map(|name| name.as_str().expect("wire name is a string").to_owned())
        .collect()
}

fn variant_names(source: &str, header: &str) -> Vec<String> {
    let (_, rest) = source
        .split_once(header)
        .unwrap_or_else(|| panic!("`{header}` not found"));
    let (body, _) = rest.split_once('}').expect("enum body closes");
    body.split([',', '\n'])
        .map(str::trim)
        .filter(|item| !item.is_empty() && !item.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

fn serialized<T: Serialize>(variants: &[T]) -> Vec<String> {
    variants
        .iter()
        .map(|variant| {
            let value = serde_json::to_value(variant).expect("variant serializes");
            value.as_str().expect("variant is a string").to_owned()
        })
        .collect()
}

#[test]
fn blend_mode_and_transition_kind_variants_match_kotlin() {
    let kotlin = read_source(KOTLIN_MODEL);
    let rust = read_source(RUST_CLIP);

    let blend = serialized(&[
        BlendMode::Normal,
        BlendMode::Add,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
    ]);
    assert_eq!(
        variant_names(&rust, "pub enum BlendMode {").len(),
        blend.len(),
        "BlendMode has variants missing from this test"
    );
    assert_eq!(blend, fixture_names("BlendMode"));
    assert_eq!(blend, variant_names(&kotlin, "enum class BlendMode {"));

    let transition = serialized(&[
        TransitionKind::FadeFromBlack,
        TransitionKind::CrossDissolve,
        TransitionKind::Wipe,
    ]);
    assert_eq!(
        variant_names(&rust, "pub enum TransitionKind {").len(),
        transition.len(),
        "TransitionKind has variants missing from this test"
    );
    assert_eq!(transition, fixture_names("TransitionKind"));
    assert_eq!(
        transition,
        variant_names(&kotlin, "enum class TransitionKind {")
    );
}
