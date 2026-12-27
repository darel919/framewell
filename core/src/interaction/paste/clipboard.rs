use crate::model::Clip;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clipboard {
    pub clip: Clip,
}
