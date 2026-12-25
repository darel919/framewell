use crate::export::geometry::{self, Size};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    HeightLimit {
        source_width: i64,
        source_height: i64,
        short_edge: i64,
    },
    OutputSize {
        source_width: i64,
        source_height: i64,
        short_edge: i64,
        exact: bool,
        delivery_target: bool,
    },
    ScaledSize {
        source_width: i64,
        source_height: i64,
        height_limit: Option<i64>,
    },
}

pub fn call(request: Request) -> Result<Value, String> {
    Ok(match request {
        Request::HeightLimit {
            source_width,
            source_height,
            short_edge,
        } => json!(geometry::height_limit(
            size(source_width, source_height),
            short_edge
        )),
        Request::OutputSize {
            source_width,
            source_height,
            short_edge,
            exact,
            delivery_target,
        } => {
            let preset = geometry::Preset {
                short_edge,
                exact,
                delivery_target,
            };
            json!(geometry::output_size(
                size(source_width, source_height),
                preset
            ))
        }
        Request::ScaledSize {
            source_width,
            source_height,
            height_limit,
        } => json!(geometry::scaled_to_height(
            size(source_width, source_height),
            height_limit
        )),
    })
}

fn size(width: i64, height: i64) -> Size {
    Size { width, height }
}
