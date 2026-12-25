use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    #[serde(rename = "timelineLead")]
    Lead { viewport_px: f32 },
    #[serde(rename = "clipDragMoves")]
    DragMoves {
        editable: bool,
        selected: bool,
        long_pressed: bool,
    },
}

pub fn run(request: Request) -> Value {
    match request {
        Request::Lead { viewport_px } => json!(lead_px(viewport_px)),
        Request::DragMoves {
            editable,
            selected,
            long_pressed,
        } => json!(drag_moves(editable, selected, long_pressed)),
    }
}

pub fn lead_px(viewport_px: f32) -> f32 {
    viewport_px.max(0.0) / 2.0
}

pub fn drag_moves(editable: bool, selected: bool, long_pressed: bool) -> bool {
    editable && (selected || long_pressed)
}
