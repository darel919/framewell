use framewell_core::color::hdr::Hdr;
use framewell_core::model::{GradeMask, MaskShape, Project};
use framewell_core::render::ducking::curve::{CurveRequest, source_db};
use framewell_core::render::effects::{
    Effect, Parameter, builtin_effects, contract_violations, keyframeable_ids,
};
use framewell_core::render::hdr_display::{PreviewRange, preview_range};
use framewell_core::render::plan::mask::coverage;
use framewell_core::render::requests::call;
use framewell_core::render::software::plan::needs;
use serde_json::{Value, json};

const TOLERANCE: f64 = 1e-4;

fn render(request: Value) -> Value {
    call(request).expect("render request succeeds")
}

fn assert_close(value: &Value, expected: f64) {
    let actual = value.as_f64().expect("number");
    assert!(
        (actual - expected).abs() < TOLERANCE,
        "{actual} != {expected}"
    );
}

fn sequence_project(fps: (u32, u32), media: Value, tracks: Value) -> Value {
    json!({
        "activeSequenceId": "sequence-main",
        "media": media,
        "sequences": [{
            "id": "sequence-main",
            "fpsNum": fps.0,
            "fpsDen": fps.1,
            "width": 1920,
            "height": 1080,
            "tracks": tracks,
        }],
    })
}

fn parameter(id: &'static str, default: f32) -> Parameter {
    Parameter {
        id,
        label_key: "label",
        min: 0.0,
        max: 1.0,
        step: 0.01,
        decimals: 2,
        default,
        keyframeable: false,
    }
}

#[test]
fn every_builtin_effect_satisfies_the_contract() {
    let violations: Vec<String> = builtin_effects()
        .iter()
        .flat_map(contract_violations)
        .collect();
    assert!(violations.is_empty(), "{violations:?}");
}

#[test]
fn contract_reports_blank_duplicate_and_out_of_range_parameters() {
    let broken = Effect {
        id: "geometry",
        version: 1,
        in_use: |_| false,
        pass: |_| None,
        parameters: vec![
            Parameter {
                id: " ",
                ..parameter("blank", 0.5)
            },
            Parameter {
                min: -1.0,
                ..parameter("x", 2.0)
            },
            parameter("x", 0.0),
        ],
    };
    let report = contract_violations(&broken).join("\n");
    assert!(report.contains("parameter id is blank"));
    assert!(report.contains("default is outside the range"));
    assert!(report.contains("duplicate parameter id"));
}

#[test]
fn shipped_parameter_ids_still_resolve() {
    let shipped = [
        ("geometry", "x"),
        ("geometry", "cropBottom"),
        ("opacity", "opacity"),
        ("chromaKey", "similarity"),
        ("chromaKey", "spill"),
        ("grade", "hueDegrees"),
        ("lut", "lutIntensity"),
        ("mask", "centerY"),
        ("mask", "feather"),
        ("grain", "chroma"),
    ];
    let effects = builtin_effects();
    for (effect_id, parameter_id) in shipped {
        let resolved = effects
            .iter()
            .find(|effect| effect.id == effect_id)
            .is_some_and(|effect| effect.parameters.iter().any(|p| p.id == parameter_id));
        assert!(resolved, "{effect_id}.{parameter_id} no longer resolves");
    }
}

#[test]
fn keyframeable_ids_are_exactly_the_nine_transform_keys() {
    let mut ids = keyframeable_ids();
    ids.sort_unstable();
    assert_eq!(
        ids,
        [
            "cropBottom",
            "cropLeft",
            "cropRight",
            "cropTop",
            "opacity",
            "rotation",
            "scale",
            "x",
            "y",
        ]
    );
}

#[test]
fn mask_coverage_covers_rectangles_feathers_ellipses_and_rotation() {
    let square = GradeMask::default();
    assert_eq!(coverage(&square, 0.5, 0.5, 1.0), 1.0);
    assert_eq!(coverage(&square, 0.05, 0.5, 1.0), 0.0);
    let inverted = GradeMask {
        invert: true,
        ..square
    };
    assert_eq!(coverage(&inverted, 0.5, 0.5, 1.0), 0.0);
    assert_eq!(coverage(&inverted, 0.05, 0.5, 1.0), 1.0);

    let top_half = GradeMask {
        center_y: 0.25,
        ..square
    };
    assert_eq!(coverage(&top_half, 0.5, 0.75, 1.0), 1.0);
    assert_eq!(coverage(&top_half, 0.5, 0.25, 1.0), 0.0);

    let soft = GradeMask {
        feather: 1.0,
        ..square
    };
    assert!((coverage(&soft, 0.75, 0.5, 1.0) - 0.5).abs() < 1e-5);
    assert_eq!(coverage(&soft, 0.5, 0.5, 1.0), 1.0);
    assert_eq!(coverage(&soft, 0.95, 0.5, 1.0), 0.0);

    let ellipse = GradeMask {
        shape: MaskShape::Ellipse,
        ..square
    };
    assert_eq!(coverage(&square, 0.74, 0.74, 1.0), 1.0);
    assert_eq!(coverage(&ellipse, 0.74, 0.74, 1.0), 0.0);

    let bar = GradeMask {
        width: 0.8,
        height: 0.1,
        ..square
    };
    assert_eq!(coverage(&bar, 0.5, 0.8, 1.0), 0.0);
    let turned = GradeMask {
        rotation: 90.0,
        ..bar
    };
    assert_eq!(coverage(&turned, 0.5, 0.8, 1.0), 1.0);
}

fn curve_request(value: Value) -> CurveRequest {
    serde_json::from_value(value).expect("curve request")
}

#[test]
fn ducking_maps_each_envelope_only_while_its_source_plays() {
    let request = curve_request(json!({
        "ducking": {},
        "durationUs": 3_000_000,
        "sources": [
            { "startUs": 500_000, "endUs": 1_000_000, "sourceInUs": 0, "speed": 1.0 },
            { "startUs": 2_000_000, "endUs": 4_000_000, "sourceInUs": 0, "speed": 1.0 },
        ],
        "envelopes": [vec![-10.0; 50], vec![-30.0; 200]],
    }));
    let db = source_db(&request);
    assert_eq!(db.len(), 300);
    assert!(db[..50].iter().all(|&level| level == -120.0));
    assert!(db[50..100].iter().all(|&level| level == -10.0));
    assert!(db[100..200].iter().all(|&level| level == -120.0));
    assert!(db[200..].iter().all(|&level| level == -30.0));
}

#[test]
fn ducking_source_offset_and_speed_select_the_envelope_and_stop_at_its_end() {
    let envelope: Vec<f32> = (0..200).map(|index| index as f32).collect();
    let request = curve_request(json!({
        "ducking": {},
        "durationUs": 1_000_000,
        "sources": [{ "startUs": 0, "endUs": 1_000_000, "sourceInUs": 500_000, "speed": 2.0 }],
        "envelopes": [envelope],
    }));
    let db = source_db(&request);
    for (window, level) in db[..75].iter().enumerate() {
        assert_eq!(*level, 50.0 + 2.0 * window as f32);
    }
    assert!(db[75..].iter().all(|&level| level == -120.0));
}

#[test]
fn ducking_sources_keep_only_media_that_carries_audio() {
    let request = render(json!({
        "op": "duckingSources",
        "sourceTrackId": "narration",
        "project": sequence_project(
            (25, 1),
            json!([
                { "id": "m1", "kind": "audio", "edgeHash": "e1" },
                { "id": "m2", "kind": "video", "hasAudio": false, "edgeHash": "e2" },
            ]),
            json!([{
                "id": "narration",
                "kind": "audio",
                "clips": [
                    { "id": "c1", "mediaId": "m1", "startUs": 0, "durationUs": 1_000_000, "sourceInUs": 250_000 },
                    { "id": "c2", "mediaId": "m2", "startUs": 1_000_000, "durationUs": 1_000_000 },
                ],
            }]),
        ),
    }));
    assert_eq!(
        request,
        json!([{
            "mediaId": "m1",
            "identity": "e1",
            "startUs": 0,
            "endUs": 1_000_000,
            "sourceInUs": 250_000,
            "speed": 1.0,
        }])
    );
}

#[test]
fn render_window_clamps_to_the_timeline_and_one_frame() {
    let project = sequence_project(
        (25, 1),
        json!([]),
        json!([{
            "id": "t",
            "kind": "video",
            "clips": [{ "startUs": 0, "durationUs": 2_000_000 }],
        }]),
    );
    let early =
        render(json!({ "op": "renderWindow", "project": project, "startUs": -5, "endUs": null }));
    assert_eq!(early, json!({ "startUs": 0, "endUs": 2_000_000 }));
    let late = render(
        json!({ "op": "renderWindow", "project": project, "startUs": 5_000_000, "endUs": null }),
    );
    assert_eq!(late, json!({ "startUs": 1_960_000, "endUs": 2_000_000 }));
}

#[test]
fn output_rate_defaults_to_the_sequence_rate_and_scales_overlays() {
    let project = sequence_project((30_000, 1001), json!([]), json!([]));
    let whole = render(json!({
        "op": "outputRate",
        "project": project,
        "exportFrameRate": null,
        "outputHeight": 540,
    }));
    assert_eq!(whole["rate"], json!({ "num": 30, "den": 1 }));
    assert_eq!(whole["nominal"], json!(30));
    assert_close(&whole["overlayScale"], 0.5);

    let exported = render(json!({
        "op": "outputRate",
        "project": project,
        "exportFrameRate": { "num": 24_000, "den": 1001 },
        "outputHeight": 540,
    }));
    assert_eq!(exported["rate"], json!({ "num": 24_000, "den": 1001 }));
    assert_eq!(exported["nominal"], json!(24));
}

#[test]
fn gap_images_and_still_durations_follow_the_rules() {
    let transparent = render(json!({
        "op": "gapImage",
        "kind": "transparent",
        "width": 1920,
        "height": 1080,
    }));
    assert_eq!(
        transparent,
        json!({ "name": "transparent-1920x1080", "width": 1920, "height": 1080 })
    );
    let black = render(json!({ "op": "gapImage", "kind": "black", "width": 1920, "height": 1080 }));
    assert_eq!(
        black,
        json!({ "name": "black-2x2", "width": 2, "height": 2 })
    );
    let rounded = render(json!({ "op": "stillDurationMs", "durationUs": 1_500 }));
    assert_eq!(rounded, json!(2));
    let floored = render(json!({ "op": "stillDurationMs", "durationUs": 0 }));
    assert_eq!(floored, json!(1));
}

#[test]
fn generator_gap_without_a_generator_is_rejected() {
    let error = call(json!({
        "op": "gapImage",
        "kind": "generator",
        "width": 1920,
        "height": 1080,
    }))
    .expect_err("a generator gap needs its generator");
    assert_eq!(error, "generator gap needs a generator");
}

#[test]
fn audio_shaping_applies_track_gain_and_the_pan_law() {
    let plan = render(json!({
        "op": "audioShaping",
        "clip": {
            "startUs": 400_000,
            "durationUs": 2_000_000,
            "fadeInUs": 100_000,
            "fadeOutUs": 200_000,
        },
        "trackGainDb": -6.0206,
        "trackPan": 0.5,
        "segmentStartUs": 1_000_000,
    }));
    assert_close(&plan["gain"], 0.5);
    assert_close(&plan["leftGain"], 0.5);
    assert_close(&plan["rightGain"], 1.0);
    assert_eq!(plan["clipOffsetUs"], json!(600_000));
    assert_eq!(plan["clipDurationUs"], json!(2_000_000));
    assert_eq!(plan["fadeInUs"], json!(100_000));
    assert_eq!(plan["fadeOutUs"], json!(200_000));
}

#[test]
fn visual_plan_uses_effects_when_enabled_and_retimes_in_preview_and_export() {
    let clip = json!({
        "startUs": 0,
        "durationUs": 1_000_000,
        "speed": 0.5,
        "smoothRetime": true,
        "chromaKey": { "color": [0.0, 1.0, 0.0], "similarity": 0.4, "smoothness": 0.1, "spill": 0.2 },
        "mask": { "width": 0.5, "height": 0.5 },
        "filmGrain": { "amount": 0.5, "size": 1.0, "chroma": 0.5 },
        "transitionIn": { "kind": "fadeFromBlack", "durationUs": 500_000 },
    });
    let request = |effects: bool| {
        render(json!({
            "op": "clipVisual",
            "clip": clip,
            "outputWidth": 1920,
            "outputHeight": 1080,
            "adjustment": false,
            "effects": effects,
        }))
    };

    let enabled = request(true);
    assert!(!enabled["chromaKey"].is_null());
    assert_close(&enabled["grain"]["pixelsPerTexel"], 1.0);
    assert_close(&enabled["grain"]["strength"], 0.06);
    assert_eq!(enabled["transition"]["mode"], json!(1.0));
    assert_eq!(enabled["transition"]["durationUs"], json!(500_000));
    assert_eq!(enabled["retime"], json!(true));

    let disabled = request(false);
    assert!(disabled["chromaKey"].is_null());
    assert!(disabled["mask"].is_null());
    assert!(disabled["grain"].is_null());
    assert_eq!(disabled["transition"]["mode"], json!(0.0));
    assert!(disabled["transition"]["durationUs"].is_null());
    assert_eq!(disabled["retime"], json!(true));
    assert_close(&disabled["aspect"], 1920.0 / 1080.0);
}

#[test]
fn adjustments_split_covered_layers_and_mark_straight_inputs() {
    let project = sequence_project(
        (25, 1),
        json!([{ "id": "m1", "kind": "video", "edgeHash": "e1" }]),
        json!([
            { "id": "a", "kind": "video", "clips": [{ "kind": "adjustment", "startUs": 0, "durationUs": 1_000_000 }] },
            { "id": "b", "kind": "video", "clips": [{ "mediaId": "m1", "startUs": 0, "durationUs": 500_000 }] },
            { "id": "c", "kind": "video", "clips": [{ "kind": "adjustment", "startUs": 0, "durationUs": 1_000_000 }] },
        ]),
    );
    let plan = render(json!({
        "op": "adjustments",
        "project": project,
        "videoTrackIds": ["a", "b", "c"],
        "windowStartUs": 0,
        "windowEndUs": 1_000_000,
        "effects": true,
    }));
    let expected_composed = json!({ "layer": 2, "clipIndex": 0, "startUs": 0, "endUs": 1_000_000, "straightInput": false });
    let expected_covered = json!({ "layer": 0, "clipIndex": 0, "startUs": 0, "endUs": 1_000_000, "straightInput": false });
    assert_eq!(plan["composed"], json!([expected_composed]));
    assert_eq!(plan["perLayer"], json!([expected_covered]));

    let beneath = render(json!({
        "op": "adjustmentsBeneath",
        "placements": [
            { "layer": 2, "clipIndex": 0, "startUs": 0, "endUs": 1_000_000, "straightInput": false },
            { "layer": 2, "clipIndex": 1, "startUs": 0, "endUs": 1_000_000, "straightInput": false },
            { "layer": 0, "clipIndex": 0, "startUs": 0, "endUs": 1_000_000, "straightInput": false },
        ],
        "layer": 1,
        "startUs": 0,
        "endUs": 500_000,
        "clipOutput": false,
    }));
    assert_eq!(beneath.as_array().map(Vec::len), Some(2));
    assert_eq!(beneath[0]["straightInput"], json!(false));
    assert_eq!(beneath[1]["straightInput"], json!(true));
}

#[test]
fn motion_plan_follows_the_pyramid_schedule() {
    let plan = render(json!({ "op": "motionPlan", "width": 1920, "height": 1080 }));
    let levels = plan["levels"].as_array().expect("levels");
    assert_eq!(levels.len(), 4);
    assert_eq!(levels[0]["divisor"], json!(16));
    assert_eq!(levels[0]["lumaWidth"], json!(120));
    assert_eq!(levels[0]["lumaHeight"], json!(67));
    assert_eq!(levels[0]["cellsWidth"], json!(60));
    assert_eq!(levels[0]["cellsHeight"], json!(33));
    assert_eq!(levels[3]["divisor"], json!(4));
    assert_eq!(levels[3]["cellsWidth"], json!(240));
    assert_eq!(levels[3]["cellsHeight"], json!(135));
    assert_eq!(levels[0]["lumaStride"], json!(4.0));
    assert_eq!(levels[3]["lumaStride"], json!(1.0));
}

fn pq_project(offline: bool, proxy: Option<&str>) -> Project {
    let mut media = json!({
        "id": "m1", "uri": "file:///m1.mp4", "kind": "video", "width": 1920, "height": 1080,
        "offline": offline, "colour": {"standard": "BT2020", "transfer": "PQ"},
    });
    if let Some(path) = proxy {
        media["proxyPath"] = json!(path);
    }
    serde_json::from_value(json!({
        "activeSequenceId": "seq",
        "media": [media],
        "sequences": [{
            "id": "seq", "name": "Main", "width": 1920, "height": 1080,
            "tracks": [{"id": "v1", "kind": "video", "clips": [{
                "id": "c1", "mediaId": "m1", "startUs": 0, "durationUs": 1_000_000, "sourceInUs": 0,
            }]}],
        }],
    }))
    .expect("proxy project fixture")
}

#[test]
fn an_offline_verified_sdr_proxy_is_the_source_and_is_not_decoded_as_hdr() {
    let project = pq_project(true, Some("/cache/m1/proxy.mp4"));
    assert_eq!(preview_range(&project, false), PreviewRange::Sdr);
    let found = needs(&project, 0, (1920, 1080)).expect("needs resolve");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].location, "/cache/m1/proxy.mp4");
    assert_eq!(found[0].hdr, None);
}

#[test]
fn relinking_the_original_drops_the_stale_proxy_and_restores_its_hdr_source() {
    let project = pq_project(false, Some("/cache/m1/proxy.mp4"));
    assert_eq!(preview_range(&project, false), PreviewRange::Hdr);
    let found = needs(&project, 0, (1920, 1080)).expect("needs resolve");
    assert_eq!(found[0].location, "file:///m1.mp4");
    assert_eq!(found[0].hdr, Some(Hdr::Pq));
}

#[test]
fn an_offline_original_without_a_verified_proxy_provides_no_source() {
    let project = pq_project(true, None);
    let found = needs(&project, 0, (1920, 1080)).expect("needs resolve");
    assert!(found.is_empty());
}
