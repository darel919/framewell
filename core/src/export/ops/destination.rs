use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    DestinationPlan {
        pending: bool,
        new_document: bool,
        existing_bytes: Option<i64>,
    },
}

pub(super) fn call(request: Request) -> Result<Value, String> {
    let Request::DestinationPlan {
        pending,
        new_document,
        existing_bytes,
    } = request;
    Ok(json!(plan(pending, new_document, existing_bytes)))
}

fn plan(pending: bool, new_document: bool, existing_bytes: Option<i64>) -> &'static str {
    if pending {
        "pending"
    } else if new_document && existing_bytes == Some(0) {
        "direct"
    } else {
        "refuse"
    }
}

#[cfg(test)]
mod tests {
    use super::plan;

    #[test]
    fn accepts_only_pending_rows_or_empty_new_documents() {
        assert_eq!(plan(true, false, Some(10)), "pending");
        assert_eq!(plan(false, true, Some(0)), "direct");
        assert_eq!(plan(false, false, Some(0)), "refuse");
        assert_eq!(plan(false, true, Some(10)), "refuse");
        assert_eq!(plan(false, true, None), "refuse");
    }
}
