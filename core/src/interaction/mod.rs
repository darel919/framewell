mod commands;
mod drag;
mod placement;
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
}

pub fn call(request: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request).map_err(|error| error.to_string())?;
    Ok(match request {
        Request::Selection(request) => selection::run(request),
        Request::Drag(request) => drag::run(request),
        Request::Edit(request) => commands::run(request),
        Request::Placement(request) => placement::run(request),
    })
}
