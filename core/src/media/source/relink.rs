use crate::model::Media;
use crate::store::relink;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub name: String,
    pub size_bytes: i64,
    pub modified_ms: i64,
    #[serde(rename = "virtual")]
    pub is_virtual: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub media: Box<Media>,
    pub candidate: Candidate,
    pub content_hash: Option<String>,
}

pub fn needs_content_hash(query: &Query) -> bool {
    matches_with_hash(&query.media, &query.candidate, &query.media.edge_hash)
}

pub fn matches(query: &Query) -> bool {
    match &query.content_hash {
        Some(hash) => matches_with_hash(&query.media, &query.candidate, hash),
        None => false,
    }
}

fn matches_with_hash(media: &Media, candidate: &Candidate, edge_hash: &str) -> bool {
    let Ok(size) = u64::try_from(candidate.size_bytes) else {
        return false;
    };
    let name = candidate.name.as_str();
    !candidate.is_virtual && relink::matches(media, name, size, candidate.modified_ms, edge_hash)
}
