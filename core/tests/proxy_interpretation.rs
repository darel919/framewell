use framewell_core::color::hdr::Hdr;
use framewell_core::model::Project;
use framewell_core::reference::timeline::source::{interpreted_hdr, source_choice, source_hdr};
use framewell_core::render::hdr_display::timeline_hdr;
use framewell_core::render::software::plan::needs;
use serde_json::{Value, json};

const ORIGINAL: &str = "file:///m1.mp4";
const PROXY: &str = "/cache/m1/proxy.mp4";

fn media_json(offline: bool, proxy: bool, colour: Value) -> Value {
    let mut media = json!({
        "id": "m1", "uri": ORIGINAL, "kind": "video", "width": 1920, "height": 1080,
        "offline": offline, "colour": colour,
    });
    if proxy {
        media["proxyPath"] = json!(PROXY);
    }
    media
}

fn project(media: &Value) -> Project {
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
    .expect("proxy interpretation fixture")
}

fn media(value: &Value) -> framewell_core::model::Media {
    serde_json::from_value(value.clone()).expect("media fixture")
}

fn colours() -> [Value; 4] {
    [
        Value::Null,
        json!({"standard": "BT709", "transfer": "SDR"}),
        json!({"standard": "BT2020", "transfer": "PQ"}),
        json!({"standard": "BT2020", "transfer": "HLG"}),
    ]
}

#[test]
fn every_consumer_reads_the_same_hdr_interpretation_for_each_proxy_choice() {
    for offline in [false, true] {
        for proxy in [false, true] {
            for colour in colours() {
                let value = media_json(offline, proxy, colour);
                let found = media(&value);
                let expected = interpreted_hdr(&found, false);
                assert_eq!(source_hdr(&found), expected, "{value}");
                assert_eq!(interpreted_hdr(&found, true), expected, "{value}");
                assert_eq!(timeline_hdr(&project(&value)), expected, "{value}");
                let scoped = needs(&project(&value), 0, (1920, 1080)).expect("needs resolve");
                if let Some(need) = scoped.first() {
                    assert_eq!(need.location, source_choice(&found, false).location());
                    assert_eq!(need.hdr, expected, "{value}");
                }
            }
        }
    }
}

#[test]
fn an_offline_proxy_is_interpreted_as_sdr_whatever_the_original_is() {
    let value = media_json(true, true, json!({"standard": "BT2020", "transfer": "PQ"}));
    let found = media(&value);
    assert!(source_choice(&found, false).is_proxy());
    assert_eq!(source_choice(&found, false).location(), PROXY);
    assert_eq!(interpreted_hdr(&found, false), None);
    assert_eq!(timeline_hdr(&project(&value)), None);
}

#[test]
fn requesting_proxies_keeps_an_online_hdr_original_and_proxies_an_online_sdr_one() {
    let hdr = media_json(
        false,
        true,
        json!({"standard": "BT2020", "transfer": "HLG"}),
    );
    let hdr = media(&hdr);
    assert!(!source_choice(&hdr, true).is_proxy());
    assert_eq!(source_choice(&hdr, true).location(), ORIGINAL);
    assert_eq!(interpreted_hdr(&hdr, true), Some(Hdr::Hlg));

    let sdr = media_json(false, true, json!({"standard": "BT709", "transfer": "SDR"}));
    let sdr = media(&sdr);
    assert!(source_choice(&sdr, true).is_proxy());
    assert_eq!(source_choice(&sdr, true).location(), PROXY);
    assert_eq!(interpreted_hdr(&sdr, true), None);
}
