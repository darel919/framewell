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
    FolderNames {
        display_name: String,
        taken: Vec<String>,
        job_id: String,
    },
    FolderStage {
        renamable: bool,
    },
    DiscardUnverified {
        source_present: bool,
        existing_bytes: Option<i64>,
        source_bytes: i64,
        verified: bool,
    },
}

pub(super) fn call(request: Request) -> Result<Value, String> {
    match request {
        Request::DestinationPlan {
            pending,
            new_document,
            existing_bytes,
            owned,
        } => Ok(json!(plan(pending, new_document, existing_bytes, owned))),
        Request::FolderNames {
            display_name,
            taken,
            job_id,
        } => Ok(folder_names(&display_name, &taken, &job_id)),
        Request::FolderStage { renamable } => Ok(json!(folder_stage(renamable))),
        Request::DiscardUnverified {
            source_present,
            existing_bytes,
            source_bytes,
            verified,
        } => Ok(json!(discard_unverified(
            source_present,
            existing_bytes,
            source_bytes,
            verified
        ))),
    }
}

fn discard_unverified(
    source_present: bool,
    existing_bytes: Option<i64>,
    source_bytes: i64,
    verified: bool,
) -> &'static str {
    let matches = verified && existing_bytes == Some(source_bytes);
    match existing_bytes {
        Some(bytes) if source_present && bytes > 0 && !matches => "discard",
        _ => "keep",
    }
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
        "renameRequired"
    } else if new_document && owned && existing_bytes.is_some_and(|bytes| bytes > 0) {
        "renameRequired"
    } else {
        "refuse"
    }
}

fn folder_names(display_name: &str, taken: &[String], job_id: &str) -> Value {
    let job: String = job_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    json!({
        "name": unique_name(display_name, taken),
        "temp": format!(".{job}.framewell-part"),
    })
}

fn folder_stage(renamable: bool) -> &'static str {
    if renamable { "rename" } else { "refuse" }
}

fn unique_name(display_name: &str, taken: &[String]) -> String {
    let free = |candidate: &str| {
        !taken
            .iter()
            .any(|name| name.eq_ignore_ascii_case(candidate))
    };
    if free(display_name) {
        return display_name.to_owned();
    }
    let (stem, extension) = match display_name.rfind('.') {
        Some(dot) if dot > 0 => display_name.split_at(dot),
        _ => (display_name, ""),
    };
    (1usize..)
        .map(|number| format!("{stem} ({number}){extension}"))
        .find(|candidate: &String| free(candidate))
        .unwrap_or_else(|| display_name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{discard_unverified, folder_names, folder_stage, plan, unique_name};

    #[test]
    fn a_partial_document_is_discarded_only_when_its_source_is_known_and_it_does_not_verify() {
        assert_eq!(discard_unverified(true, Some(10), 20, false), "discard");
        assert_eq!(discard_unverified(true, Some(20), 20, false), "discard");
        assert_eq!(discard_unverified(true, Some(20), 20, true), "keep");
        assert_eq!(discard_unverified(true, Some(0), 20, false), "keep");
        assert_eq!(discard_unverified(false, Some(10), 20, false), "keep");
    }

    #[test]
    fn only_hidden_pending_rows_can_be_published_without_a_rename_stage() {
        assert_eq!(plan(true, false, Some(10), false), "pending");
        assert_eq!(plan(false, true, Some(0), false), "renameRequired");
        assert_eq!(plan(false, true, Some(0), true), "renameRequired");
        assert_eq!(plan(false, true, Some(10), true), "renameRequired");
        assert_eq!(plan(false, false, Some(0), false), "refuse");
        assert_eq!(plan(false, true, Some(10), false), "refuse");
        assert_eq!(plan(false, true, None, true), "refuse");
        assert_eq!(plan(false, true, Some(-1), true), "refuse");
    }

    #[test]
    fn a_free_name_is_kept_and_a_taken_name_is_numbered_before_its_extension() {
        assert_eq!(unique_name("Cut.mp4", &[]), "Cut.mp4");
        assert_eq!(
            unique_name("Cut.mp4", &["cut.MP4".to_owned()]),
            "Cut (1).mp4"
        );
        let taken = ["Cut.mp4".to_owned(), "Cut (1).mp4".to_owned()];
        assert_eq!(unique_name("Cut.mp4", &taken), "Cut (2).mp4");
        assert_eq!(
            unique_name(".hidden", &[".hidden".to_owned()]),
            ".hidden (1)"
        );
        assert_eq!(unique_name("Cut", &["Cut".to_owned()]), "Cut (1)");
    }

    #[test]
    fn the_temporary_name_is_stable_for_one_job_and_cannot_carry_a_path() {
        let first = folder_names("Cut.mp4", &[], "job-1/../x");
        assert_eq!(first["temp"], ".job-1x.framewell-part");
        assert_eq!(first["name"], "Cut.mp4");
        assert_eq!(first, folder_names("Cut.mp4", &[], "job-1/../x"));
        assert!(!first["temp"].as_str().unwrap_or_default().contains('/'));
    }

    #[test]
    fn a_provider_that_cannot_rename_is_refused() {
        assert_eq!(folder_stage(true), "rename");
        assert_eq!(folder_stage(false), "refuse");
    }
}
