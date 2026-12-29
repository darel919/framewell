use framewell_core::interaction::call;
use framewell_core::model::Clip;
use serde_json::{Value, json};

fn beat_edits(clip: &Clip, beats_us: &[i64], names: &[&str]) -> Value {
    call(json!({
        "op": "beatMarkers",
        "clip": clip,
        "beatsUs": beats_us,
        "names": names,
    }))
    .expect("beat request succeeds")
}

#[test]
fn places_markers_at_speed_scaled_times_and_keeps_only_beats_inside_the_clip() {
    let clip = Clip {
        start_us: 1_000_000,
        duration_us: 4_000_000,
        speed: 2.0,
        ..Clip::default()
    };

    let edits = beat_edits(
        &clip,
        &[0, 1_000_000, 3_000_000, 9_000_000],
        &["Beat 1", "Beat 2", "Beat 3", "Beat 4"],
    );

    assert_eq!(edits[0]["op"], "addMarkers");
    let markers = &edits[0]["markers"];
    assert_eq!(markers.as_array().map(Vec::len), Some(3));
    assert_eq!(markers[0]["timeUs"], 1_000_000);
    assert_eq!(markers[0]["name"], "Beat 1");
    assert_eq!(markers[0]["colorArgb"], 0xFFA8_55F7_u64);
    assert_eq!(markers[1]["timeUs"], 1_500_000);
    assert_eq!(markers[2]["timeUs"], 2_500_000);
    assert_eq!(markers[2]["name"], "Beat 3");
}

#[test]
fn adds_nothing_when_every_beat_falls_outside_the_clip() {
    let clip = Clip {
        start_us: 1_000_000,
        duration_us: 1_000_000,
        speed: 1.0,
        ..Clip::default()
    };

    let edits = beat_edits(&clip, &[5_000_000, 6_000_000], &["Beat 1", "Beat 2"]);

    assert_eq!(edits, json!([]));
}
