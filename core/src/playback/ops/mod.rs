mod effects;
mod frames;
mod mix;
mod position;
mod timeline;

use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Request {
    Timeline(timeline::Request),
    Frames(frames::Request),
    Effects(effects::Request),
    Position(position::Request),
    Mix(mix::Request),
}

pub fn call(request: Request) -> Result<Value, String> {
    match request {
        Request::Timeline(request) => timeline::call(request),
        Request::Frames(request) => frames::call(request),
        Request::Effects(request) => effects::call(request),
        Request::Position(request) => position::call(request),
        Request::Mix(request) => mix::call(request),
    }
}
