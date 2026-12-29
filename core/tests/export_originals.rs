use framewell_core::export::call;
use framewell_core::reference;
use serde_json::{Value, json};

const ORIGINAL: &str = "content://media/original";
const PROXY: &str = "/cache/proxy.mp4";

fn project() -> Value {
    json!({
        "renderer": "software",
        "activeSequenceId": "main",
        "sequences": [{"id": "main", "tracks": [{"clips": [{"mediaId": "clip"}]}]}],
        "media": [{
            "id": "clip",
            "uri": ORIGINAL,
            "name": "Original",
            "proxyPath": PROXY,
            "offline": false,
        }],
    })
}

#[test]
fn a_proxy_never_satisfies_the_original_media_gate() {
    let missing = call(json!({
        "op": "missingSources",
        "project": project(),
        "readable": [PROXY],
    }))
    .expect("missingSources succeeds");
    assert_eq!(missing, json!([{"name": "Original", "uri": ORIGINAL}]));

    let available = call(json!({
        "op": "missingSources",
        "project": project(),
        "readable": [ORIGINAL],
    }))
    .expect("missingSources succeeds");
    assert_eq!(available, json!([]));
}

#[test]
fn export_renders_the_original_even_when_the_saved_media_is_offline() {
    let mut saved = project();
    saved["media"][0]["offline"] = json!(true);
    let cleaned =
        call(json!({"op": "originalsOnly", "project": saved})).expect("originalsOnly succeeds");
    let choice = reference::call(json!({
        "op": "sourceSelection",
        "media": cleaned["media"][0],
        "useProxies": true,
    }))
    .expect("sourceSelection succeeds");
    assert_eq!(choice["location"], ORIGINAL);
    assert_eq!(choice["proxy"], false);
}
