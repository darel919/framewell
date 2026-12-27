use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    DestinationPlan {
        pending: bool,
        new_document: bool,
        existing_bytes: Option<i64>,
        #[serde(default)]
        owned: bool,
    },
}

pub(super) fn call(request: Request) -> Result<Value, String> {
    let Request::DestinationPlan {
        pending,
        new_document,
        existing_bytes,
        owned,
    } = request;
    Ok(json!(plan(pending, new_document, existing_bytes, owned)))
}

fn plan(
    pending: bool,
    new_document: bool,
    existing_bytes: Option<i64>,
    owned: bool,
) -> &'static str {
    if pending {
        "pending"
    } else if new_document && existing_bytes == Some(0) {
        "direct"
    } else if new_document && owned && existing_bytes.is_some_and(|bytes| bytes > 0) {
        "recopy"
    } else {
        "refuse"
    }
}

#[cfg(test)]
mod tests {
    use super::plan;

    #[test]
    fn accepts_pending_rows_empty_new_documents_and_this_jobs_own_partial_copy() {
        assert_eq!(plan(true, false, Some(10), false), "pending");
        assert_eq!(plan(false, true, Some(0), false), "direct");
        assert_eq!(plan(false, true, Some(0), true), "direct");
        assert_eq!(plan(false, true, Some(10), true), "recopy");
        assert_eq!(plan(false, false, Some(0), false), "refuse");
        assert_eq!(plan(false, true, Some(10), false), "refuse");
        assert_eq!(plan(false, true, None, true), "refuse");
        assert_eq!(plan(false, true, Some(-1), true), "refuse");
    }
}
