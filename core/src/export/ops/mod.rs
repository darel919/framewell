mod batch;
mod checkpoint;
mod chunks;
mod destination;
mod digest;
mod image;
mod outcome;
mod plan;
mod presets;
mod queue;
mod sizes;
mod stems;

use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Request {
    Chunks(chunks::Request),
    Sizes(sizes::Request),
    Outcome(outcome::Request),
    Plan(plan::Request),
    Checkpoint(checkpoint::Request),
    Presets(presets::Request),
    Digest(digest::Request),
    Image(image::Request),
    Destination(destination::Request),
    Queue(queue::Request),
    Batch(batch::Request),
    Stems(stems::Request),
}

pub fn call(request: Request) -> Result<Value, String> {
    match request {
        Request::Chunks(request) => chunks::call(request),
        Request::Sizes(request) => sizes::call(request),
        Request::Outcome(request) => outcome::call(request),
        Request::Plan(request) => plan::call(request),
        Request::Checkpoint(request) => checkpoint::call(request),
        Request::Presets(request) => presets::call(request),
        Request::Digest(request) => digest::call(request),
        Request::Image(request) => image::call(request),
        Request::Destination(request) => destination::call(request),
        Request::Queue(request) => queue::call(request),
        Request::Batch(request) => batch::call(request),
        Request::Stems(request) => stems::call(request),
    }
}
