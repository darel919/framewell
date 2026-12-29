use framewell_core::render::requests::call;
use serde_json::{Value, json};

fn render(request: Value) -> Value {
    call(request).expect("render request succeeds")
}

fn effect_pass(clip: Value, opaque: bool) -> bool {
    let plan = render(json!({
        "op": "clipVisual",
        "clip": clip,
        "outputWidth": 1920,
        "outputHeight": 1080,
        "adjustment": false,
        "effects": true,
        "exporting": false,
        "opaque": opaque,
    }));
    plan["effectPass"].as_bool().expect("effectPass is a bool")
}

fn load_identity(proxy: Option<&str>, use_proxies: bool, output_height: i64) -> Value {
    render(json!({
        "op": "loadIdentity",
        "project": { "media": [{ "id": "m1", "kind": "video", "edgeHash": "e1", "proxyPath": proxy }] },
        "useProxies": use_proxies,
        "disableEffects": false,
        "outputWidth": 1920,
        "outputHeight": output_height,
    }))
}

fn plain_clip() -> Value {
    json!({ "startUs": 0, "durationUs": 1_000_000 })
}

#[test]
fn plain_clip_in_a_single_opaque_track_has_no_effect_pass() {
    assert!(!effect_pass(plain_clip(), true));
}

#[test]
fn clip_with_a_transform_or_in_a_composited_stack_keeps_its_effect_pass() {
    let moved = json!({ "startUs": 0, "durationUs": 1_000_000, "transform": { "x": 0.25 } });
    assert!(effect_pass(moved, true));
    assert!(effect_pass(plain_clip(), false));
}

#[test]
fn play_state_keeps_the_composition_when_no_source_or_size_changes() {
    assert_eq!(
        load_identity(None, true, 1080),
        load_identity(None, false, 1080)
    );
}

#[test]
fn play_state_changes_the_composition_when_a_proxy_or_the_size_changes() {
    let proxy = Some("/proxy/m1.mp4");
    assert_ne!(
        load_identity(proxy, true, 1080),
        load_identity(proxy, false, 1080)
    );
    assert_ne!(
        load_identity(None, false, 1080),
        load_identity(None, false, 720)
    );
}
