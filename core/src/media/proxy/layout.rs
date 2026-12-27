use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Names {
    pub root: &'static str,
    pub queue_file: &'static str,
    pub output: &'static str,
    pub manifest: &'static str,
    pub identity: &'static str,
    pub candidate: &'static str,
}

pub const NAMES: Names = Names {
    root: "proxies",
    queue_file: "queue.json",
    output: "proxy.mp4",
    manifest: "manifest.json",
    identity: "identity.key",
    candidate: "proxy.candidate.mp4",
};

pub fn segment_name(index: usize) -> String {
    format!("segment-{index:04}.mp4")
}

pub fn stale_names(names: Vec<String>) -> Vec<String> {
    names
        .into_iter()
        .filter(|name| {
            name.as_str() == NAMES.output
                || name.as_str() == NAMES.manifest
                || name.as_str() == "proxy.mp4.previous"
                || name.as_str() == "proxy.mp4.publishing"
        })
        .collect()
}
