use crate::model::Project;
use crate::reference::timeline::source::source_choice;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadRequest {
    project: Box<Project>,
    use_proxies: bool,
    disable_effects: bool,
    output_width: i64,
    output_height: i64,
}

pub fn load_identity(request: LoadRequest) -> Value {
    let sources: Vec<Value> = request
        .project
        .media
        .iter()
        .map(|media| json!(source_choice(media, request.use_proxies)))
        .collect();
    json!({
        "disableEffects": request.disable_effects,
        "outputWidth": request.output_width,
        "outputHeight": request.output_height,
        "sources": sources,
    })
}
