use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    pub key: String,
    pub online: bool,
}

pub fn offline_keys(probes: Vec<Probe>) -> Vec<String> {
    probes
        .into_iter()
        .filter(|probe| !probe.online)
        .map(|probe| probe.key)
        .collect()
}
