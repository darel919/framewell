use framewell_core::color::hdr::{Hdr, pq_oetf};
use framewell_core::compositor::Frame;
use framewell_core::edit::{Command, History, TimelineEdit, apply};
use framewell_core::export::call as export;
use framewell_core::model::{Clip, ColourTransfer, Media, Project, Us};
use framewell_core::playback::call as playback;
use framewell_core::reference::timeline::selection::plays_sound;
use framewell_core::reference::timeline::source::source_time;
use framewell_core::render::Lut3d;
use framewell_core::render::fault::{Intent, Session};
use framewell_core::render::gles::frame_plan;
use framewell_core::render::software::{FrameSource, render_delivery_observed};
use serde_json::{Value, json};
use std::cell::RefCell;

const CUT: Us = 9_970_000;
const END: Us = CUT + 2_000_000;
const DISSOLVE_US: Us = 400_000;

fn project() -> Project {
    let media = |id: &str, duration| {
        json!({
            "id": id, "uri": format!("{id}.mp4"), "durationUs": duration, "hasAudio": id == "out",
            "videoTracks": [{"index": 0, "mime": "video/hevc", "width": 1, "height": 1}],
            "selectedVideoTrackIndex": 0,
            "width": 1, "height": 1, "colour": {"standard": "BT2020", "transfer": "PQ"},
            "colourEvidence": {"codec": [{"signal": {
                "primaries": 9, "transfer": 16, "matrix": 9, "fullRange": false
            }}]}
        })
    };
    serde_json::from_value(json!({
        "activeSequenceId": "main",
        "renderer": "software",
        "media": [media("out", CUT), media("in", END - CUT)],
        "sequences": [{
            "id": "main", "width": 1, "height": 1, "colourPolicy": {"intent": "pq"},
            "tracks": [{"id": "v", "clips": [
                {"id": "out", "mediaId": "out", "durationUs": CUT},
                {"id": "in", "mediaId": "in", "startUs": CUT, "durationUs": END - CUT,
                    "transitionIn": {"kind": "crossDissolve", "durationUs": DISSOLVE_US}}
            ]}]
        }]
    }))
    .expect("old project without a direction field")
}

fn reversed(project: &Project) -> Project {
    let mut reversed = project.clone();
    let command = Command::timeline(
        "main",
        TimelineEdit::SetClipReverse {
            clip_id: "out".into(),
            reversed: true,
        },
    );
    let mut history = History::new(5);
    history.record(command.undo_scope().expect("undo scope"), project.clone());
    apply(&mut reversed, command).expect("reverse edit");
    let undo = history
        .prepare_undo(&reversed, "main")
        .expect("undo succeeds")
        .expect("undo step");
    assert!(!outgoing(&history.commit(undo)).reversed);
    let saved = serde_json::to_value(&reversed).expect("serialize direction");
    serde_json::from_value(saved).expect("reload reversed project")
}

fn outgoing(project: &Project) -> &Clip {
    &project.sequences[0].tracks[0].clips[0]
}

fn route(project: &Project, encoders: Value) -> Value {
    export(json!({
        "op": "renderRoute",
        "project": project,
        "preset": {
            "id": "hdr", "videoMime": "video/hevc", "videoBitrate": 12_000_000,
            "frameRate": {"num": 27001, "den": 1000}, "hdr": true, "shortEdge": 1080
        },
        "audioOnly": false, "software": true, "encoders": encoders
    }))
    .expect("export route")
}

fn checkpoint(project: &Project) -> String {
    let route = route(
        project,
        json!([{"name": "main10", "formats": [54], "profiles": [2]}]),
    );
    assert_eq!(route["video"]["format"], 54);
    route["checkpoint"]
        .as_str()
        .expect("checkpoint key")
        .to_owned()
}

fn chunk_spans() -> Value {
    export(json!({
        "op": "planChunks", "range": {"startUs": 0, "endUs": END},
        "rate": {"num": 27001, "den": 1000}, "native": true
    }))
    .expect("chunk plan")
}

fn last_frame_of_first_chunk(spans: &Value) -> Us {
    let first_end = spans[0]["endUs"].as_i64().expect("end of first chunk");
    assert_eq!(first_end, 270_i64 * 1_000_000 * 1000 / 27_001);
    269_i64 * 1_000_000 * 1000 / 27_001
}

fn resumed_time(spans: Value) -> Us {
    let first_end = spans[0]["endUs"].as_i64().expect("end of first chunk");
    let pending = export(json!({
        "op": "pendingChunks", "spans": spans, "checkpointed": [0]
    }))
    .expect("resume pending chunks");
    let time = pending[0]["startUs"]
        .as_i64()
        .expect("resumed frame timestamp");
    assert_eq!(time, first_end);
    assert_eq!(time, 270_i64 * 1_000_000 * 1000 / 27_001);
    time
}

fn checkpoint_after_first_chunk(
    forward: &Project,
    reversed: &Project,
    ledger: &framewell_core::render::fault::Ledger,
) -> String {
    let record = json!({"bytes": 100, "sha256": "first-chunk"});
    let manifest = export(json!({
        "op": "checkpointOpen",
        "stored": null,
        "key": checkpoint(reversed),
        "sources": "originals"
    }))
    .expect("checkpoint open");
    let manifest = export(json!({
        "op": "checkpointRecord", "manifest": manifest, "chunk": 0, "file": record
    }))
    .expect("save first chunk");
    let recorded = export(json!({
        "op": "checkpointHas", "manifest": manifest.clone(), "chunk": 0, "file": record
    }))
    .expect("look up first chunk");
    assert_eq!(recorded, true);
    let mismatched_manifest = export(json!({
        "op": "checkpointOpen",
        "stored": manifest.clone(),
        "key": checkpoint(forward),
        "sources": "originals"
    }))
    .expect("forward checkpoint open");
    let mismatched = export(json!({
        "op": "checkpointHas", "manifest": mismatched_manifest, "chunk": 0, "file": record
    }))
    .expect("look up mismatched chunk");
    assert_eq!(mismatched, false);
    let manifest = export(json!({
        "op": "checkpointSetLedger", "manifest": manifest, "ledger": ledger
    }))
    .expect("persist the completed chunk ledger");
    manifest.as_str().expect("checkpoint manifest").to_owned()
}

fn restored_ledger(manifest: &str) -> framewell_core::render::fault::Ledger {
    let ledger = export(json!({
        "op": "checkpointLedger", "manifest": manifest
    }))
    .expect("restore the completed chunk ledger");
    serde_json::from_value(ledger).expect("saved render ledger")
}

struct PqFrames {
    reversed_pts: RefCell<Vec<Us>>,
}

impl FrameSource for PqFrames {
    fn frame(&self, media: &Media, _: Us) -> Result<Frame, String> {
        if media.id == "out" {
            return Err("outgoing clip requested a forward decode".into());
        }
        Ok(Frame::from_fn(1, 1, |_, _| [0.0, 0.0, 0.0, 1.0]))
    }

    fn reversed_frame(&self, media: &Media, source_us: Us) -> Result<Frame, String> {
        if media.id != "out" || !(0..CUT).contains(&source_us) {
            return Err("reverse source PTS is outside the outgoing clip".into());
        }
        self.reversed_pts.borrow_mut().push(source_us);
        Ok(pq_frame(if source_us == 0 { 1_000.0 } else { 2_000.0 }))
    }

    fn lut(&self, _: &str) -> Result<Lut3d, String> {
        Err("no LUT in fixture".into())
    }
}

fn pq_frame(nits: f64) -> Frame {
    let code = pq_oetf(nits) as f32;
    Frame::from_fn(1, 1, |_, _| [code, code, code, 1.0])
}

fn check_hold(project: &Project, resume: Us) {
    let native_route = route(
        project,
        json!([{"name": "main10", "formats": [54], "profiles": [2]}]),
    );
    assert_eq!(native_route["renderer"], "software");
    assert_eq!(native_route["compatibility"], "softwareHeldFrames");
    assert_eq!(native_route["video"]["format"], 54);
    let tail = playback(json!({
        "op": "dissolveTail", "project": project, "trackId": "v",
        "windowStartUs": resume, "windowEndUs": END, "exporting": true
    }))
    .expect("tail plan");
    assert_eq!(tail[0]["kind"], "hold");
    assert_eq!(tail[0]["precision"], "pq");
    assert_eq!(tail[0]["sourceUs"], 0);
    assert!(tail[0]["block"].is_null());
    let plan = frame_plan(project, resume, (1, 1), false, true).expect("native preview plan");
    let hold = plan.sources().next().expect("outgoing source");
    assert_eq!(hold.source_us, 0);
    assert_eq!(hold.hdr, Some(Hdr::Pq));
    assert!(hold.reversed);
}

fn check_reversed_cfr_mapping(clip: &Clip) {
    let clip = Clip {
        duration_us: 1_000_000,
        ..clip.clone()
    };
    let pts: Vec<Us> = (0..30).map(|index| index * 1_000_000 / 30).collect();
    for (index, time) in pts.iter().enumerate() {
        let source = source_time(&clip, *time);
        assert_eq!(pts.partition_point(|pts| *pts <= source), 30 - index);
    }
}

#[test]
fn m10_pq_transition_keeps_its_reversed_hold_across_chunk_resume() {
    let forward = project();
    assert!(!outgoing(&forward).reversed);
    assert!(
        serde_json::to_value(outgoing(&forward))
            .expect("clip shape")
            .get("reversed")
            .is_none()
    );
    let reversed = reversed(&forward);
    let clip = outgoing(&reversed);
    check_reversed_cfr_mapping(clip);
    assert!(source_time(clip, 0) > source_time(clip, 1_000_000));
    assert!(!plays_sound(clip, reversed.media.first()));

    let spans = chunk_spans();
    let last_frame_of_first_chunk = last_frame_of_first_chunk(&spans);
    let source = PqFrames {
        reversed_pts: RefCell::new(Vec::new()),
    };
    let draw = |time, session: &mut Session| {
        render_delivery_observed(
            &reversed,
            time,
            (1, 1),
            &source,
            session,
            ColourTransfer::Pq,
        )
        .expect("PQ delivery")
    };
    let mut continuous = Session::new(Intent::Export);
    let first_chunk_frame = draw(last_frame_of_first_chunk, &mut continuous);
    let outgoing = outgoing(&reversed);
    assert_eq!(
        source_time(outgoing, last_frame_of_first_chunk),
        *source
            .reversed_pts
            .borrow()
            .last()
            .expect("first chunk source PTS")
    );
    let manifest = checkpoint_after_first_chunk(&forward, &reversed, continuous.ledger());
    let ledger = restored_ledger(&manifest);
    let resume = resumed_time(spans);
    check_hold(&reversed, resume);
    let expected = draw(resume, &mut continuous);
    let resumed = draw(resume, &mut Session::resume(Intent::Export, ledger));
    assert_eq!(resumed, expected);
    assert!((f64::from(first_chunk_frame.pixel(0, 0)[0]) - pq_oetf(2_000.0)).abs() < 1e-5);
    assert_eq!(
        source
            .reversed_pts
            .borrow()
            .iter()
            .skip(1)
            .copied()
            .collect::<Vec<_>>(),
        vec![0, 0]
    );
    let remaining = 1.0 - (resume - CUT) as f64 / DISSOLVE_US as f64;
    assert!((f64::from(resumed.pixel(0, 0)[0]) - pq_oetf(1_000.0 * remaining)).abs() < 1e-5);
}

#[test]
fn m10_reverse_holds_without_a_native_delivery_route() {
    let project = reversed(&project());
    let unsupported = route(
        &project,
        json!([{"name": "surface", "formats": [0x7f000789], "profiles": [2]}]),
    );
    assert_eq!(unsupported["unavailable"], true);
    assert!(unsupported["video"].is_null());
    assert_eq!(unsupported["problemCode"], "reverseNeedsNative");
    assert_eq!(
        unsupported["problem"]["expected"],
        json!({"kind": "code", "value": "nativeVideoEncoder"})
    );
    assert_eq!(unsupported["problem"]["source"], "encoderCatalog");
}
