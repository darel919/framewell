use crate::model::{Generator, Us};
use crate::reference::generator::cache_name;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum GapKind {
    Transparent,
    Black,
    Generator,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GapRequest {
    kind: GapKind,
    width: i32,
    height: i32,
    generator: Option<Generator>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GapImage {
    pub name: String,
    pub width: i32,
    pub height: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StillRequest {
    duration_us: Us,
}

pub fn gap_image(request: GapRequest) -> Result<GapImage, String> {
    let (width, height) = (request.width, request.height);
    match request.kind {
        GapKind::Transparent => Ok(GapImage {
            name: format!("transparent-{width}x{height}"),
            width,
            height,
        }),
        GapKind::Black => Ok(GapImage {
            name: "black-2x2".to_string(),
            width: 2,
            height: 2,
        }),
        GapKind::Generator => {
            let generator = request
                .generator
                .ok_or_else(|| "generator gap needs a generator".to_string())?;
            Ok(GapImage {
                name: cache_name(&generator, width, height),
                width,
                height,
            })
        }
    }
}

pub fn still_duration_ms(request: StillRequest) -> Us {
    ((request.duration_us as f64 / 1000.0).round() as Us).max(1)
}
