use framewell_core::edit::Command;
use serde_json::Value;

const COMMANDS: &str = include_str!("fixtures/commands.json");

#[test]
fn every_fixture_command_decodes_and_encodes_back_unchanged() {
    let entries: Vec<Value> =
        serde_json::from_str(COMMANDS).expect("commands fixture is a JSON array");
    assert!(!entries.is_empty());
    for entry in entries {
        let command: Command = serde_json::from_value(entry.clone())
            .unwrap_or_else(|error| panic!("{entry} is not a core command: {error}"));
        let text = serde_json::to_string(&command).expect("command encodes");
        let encoded: Value = serde_json::from_str(&text).expect("encoded command is JSON");
        assert_eq!(encoded, entry);
    }
}

#[test]
fn unknown_op_is_rejected_instead_of_defaulted() {
    assert!(serde_json::from_str::<Command>(r#"{"op":"noSuchOp"}"#).is_err());
}
