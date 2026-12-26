use framewell_core::compositor::Frame;
use framewell_core::model::{Media, Project, Us};
use framewell_core::render::Lut3d;
use framewell_core::render::fault::{Intent, Session, publish};
use framewell_core::render::software::{FrameSource, render_frame_observed};
use serde_json::{Value, json};

const SECOND: Us = 1_000_000;

struct Still(Frame);

impl FrameSource for Still {
    fn frame(&self, _media: &Media, _source_time_us: Us) -> Result<Frame, String> {
        Ok(self.0.clone())
    }

    fn lut(&self, path: &str) -> Result<Lut3d, String> {
        Err(format!("no LUT source for {path}"))
    }
}

fn project(tracks: Value) -> Project {
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [{"id": "a", "uri": "a.mp4", "kind": "video"}],
        "sequences": [{
            "id": "seq",
            "name": "Main",
            "fpsNum": 30,
            "fpsDen": 1,
            "width": 4,
            "height": 4,
            "tracks": tracks
        }]
    }))
    .expect("project fixture")
}

#[test]
fn software_completes_every_scheduled_stage_at_the_first_mid_and_final_frame() {
    let project = project(json!([
        {"id": "v1", "kind": "video", "clips": [{
            "id": "graded", "mediaId": "a", "startUs": 0, "durationUs": SECOND,
            "sourceInUs": 0,
            "color": {"saturation": 0.5},
            "mask": {},
            "filmGrain": {},
            "transitionIn": {"kind": "fadeFromBlack", "durationUs": SECOND / 2}
        }]},
        {"id": "v2", "kind": "video", "clips": [{
            "id": "moved", "mediaId": "a", "startUs": 0, "durationUs": SECOND,
            "sourceInUs": 0,
            "transform": {"opacity": 0.5}
        }]}
    ]));
    let source = Still(Frame::from_fn(4, 4, |_, _| [0.5, 0.5, 0.5, 1.0]));
    for time_us in [0, SECOND / 2, SECOND - SECOND / 30] {
        let mut session = Session::new(Intent::Export);
        render_frame_observed(&project, time_us, (4, 4), &source, &mut session)
            .expect("frame renders");
        assert!(
            session.ledger().substitutions().is_empty(),
            "software left a scheduled stage undrawn at {time_us} us: {:?}",
            session.ledger().substitutions()
        );
        assert!(publish(&session, || ()).is_ok());
    }
}
