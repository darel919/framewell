mod beats;
mod commands;
mod drag;
mod ease;
mod paste;
mod placement;
mod scrub;
mod selection;
mod snap;
mod view;

use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(untagged)]
enum Request {
    Selection(selection::Request),
    Drag(drag::Request),
    Edit(commands::Request),
    Placement(placement::Request),
    Paste(paste::Request),
    Beats(beats::Request),
    Ease(ease::Request),
    Scrub(scrub::Request),
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|error| error.to_string())?;
    Ok(match request {
        Request::Selection(request) => selection::run(request),
        Request::Drag(request) => drag::run(request),
        Request::Edit(request) => commands::run(request),
        Request::Placement(request) => placement::run(request),
        Request::Paste(request) => paste::run(request),
        Request::Beats(request) => beats::run(request),
        Request::Ease(request) => ease::run(request),
        Request::Scrub(request) => scrub::run(request),
    })
}
