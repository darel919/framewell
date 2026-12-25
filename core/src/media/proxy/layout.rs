use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Names {
    pub root: &'static str,
    pub queue_file: &'static str,
    pub output: &'static str,
}

pub const NAMES: Names = Names {
    root: "proxies",
    queue_file: "queue.json",
    output: "proxy.mp4",
};

pub fn segment_name(index: usize) -> String {
    format!("segment-{index:04}.mp4")
}

pub fn stale_names(names: Vec<String>) -> Vec<String> {
    names
        .into_iter()
        .filter(|name| name.as_str() != NAMES.output)
        .collect()
}
