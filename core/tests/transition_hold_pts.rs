use framewell_core::compositor::Frame;
use framewell_core::model::{ColourTransfer, Media, Project, Us};
use framewell_core::playback::call as playback;
use framewell_core::render::Lut3d;
use framewell_core::render::fault::{Intent, Session};
use framewell_core::render::software::{FrameSource, render_delivery_observed};
use serde_json::{Value, json};
use std::cell::RefCell;

const SECOND: Us = 1_000_000;
const DISSOLVE: Us = SECOND / 2;

fn project() -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "main",
        "renderer": "software",
        "media": [
            {"id": "out", "uri": "out.mp4", "durationUs": 2 * SECOND, "width": 1, "height": 1},
            {"id": "in", "uri": "in.mp4", "durationUs": 10 * SECOND, "width": 1, "height": 1}
        ],
        "sequences": [{
            "id": "main", "width": 1, "height": 1,
            "tracks": [{"id": "v", "clips": [
                {"id": "out", "mediaId": "out", "durationUs": 2 * SECOND},
                {"id": "in", "mediaId": "in", "startUs": 2 * SECOND, "durationUs": 2 * SECOND,
                    "transitionIn": {"kind": "crossDissolve", "durationUs": DISSOLVE}}
            ]}]
        }]
    }))
    .expect("project whose outgoing clip has no footage left under the dissolve")
}

#[derive(Default)]
struct Requests(RefCell<Vec<(String, Us)>>);

impl FrameSource for Requests {
    fn frame(&self, media: &Media, source_us: Us) -> Result<Frame, String> {
        self.0.borrow_mut().push((media.id.to_string(), source_us));
        Ok(Frame::from_fn(1, 1, |_, _| [0.0, 0.0, 0.0, 1.0]))
    }

    fn reversed_frame(&self, _: &Media, _: Us) -> Result<Frame, String> {
        Err("this fixture has no reversed picture".into())
    }

    fn lut(&self, _: &str) -> Result<Lut3d, String> {
        Err("no LUT in fixture".into())
    }
}

fn native_outgoing_times(time: Us) -> Vec<Us> {
    let requests = Requests::default();
    let mut session = Session::new(Intent::Export);
    render_delivery_observed(
        &project(),
        time,
        (1, 1),
        &requests,
        &mut session,
        ColourTransfer::Sdr,
    )
    .expect("SDR delivery of the transition");
    requests
        .0
        .into_inner()
        .into_iter()
        .filter(|(id, _)| id == "out")
        .map(|(_, source_us)| source_us)
        .collect()
}

fn media3_hold() -> Value {
    let tail = playback(json!({
        "op": "dissolveTail", "project": project(), "trackId": "v",
        "windowStartUs": 0, "windowEndUs": 4 * SECOND, "exporting": true
    }))
    .expect("tail plan");
    tail.as_array()
        .expect("pieces are an array")
        .iter()
        .find(|piece| piece["kind"] == json!("hold"))
        .expect("a held outgoing frame")
        .clone()
}

#[test]
fn a_transition_hold_asks_the_native_and_media3_routes_for_the_same_source_time() {
    let hold = media3_hold();
    assert_eq!(hold["startUs"], json!(2 * SECOND));
    assert_eq!(hold["endUs"], json!(2 * SECOND + DISSOLVE));
    let expected = hold["sourceUs"].as_i64().expect("held source time");
    for time in [2 * SECOND + DISSOLVE / 2, 2 * SECOND + DISSOLVE - 1] {
        let outgoing = native_outgoing_times(time);
        assert!(
            !outgoing.is_empty(),
            "the outgoing clip is drawn at {time} us"
        );
        assert!(outgoing.iter().all(|source_us| *source_us == expected));
    }
}
