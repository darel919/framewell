use framewell_core::interaction::call;
use serde_json::json;

#[test]
fn scrub_decisions_follow_the_timeline_contract() {
    let lead = call(json!({ "type": "interaction", "op": "timelineLead", "viewportPx": 1200.0 }))
        .expect("timeline lead");
    assert_eq!(lead, json!(600.0));

    let moves = |editable: bool, selected: bool, long_pressed: bool| {
        call(json!({
            "type": "interaction",
            "op": "clipDragMoves",
            "editable": editable,
            "selected": selected,
            "longPressed": long_pressed,
        }))
        .expect("drag intent")
    };
    assert_eq!(moves(true, false, false), json!(false));
    assert_eq!(moves(true, true, false), json!(true));
    assert_eq!(moves(true, false, true), json!(true));
    assert_eq!(moves(false, true, true), json!(false));
}

#[test]
fn unknown_scrub_op_is_rejected() {
    let rejected =
        call(json!({ "type": "interaction", "op": "timelineLeadTypo", "viewportPx": 1200.0 }));
    assert!(rejected.is_err());
}
