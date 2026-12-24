use crate::model::Media;

pub fn matches(
    media: &Media,
    name: &str,
    size_bytes: u64,
    modified_ms: i64,
    edge_hash: &str,
) -> bool {
    !media.edge_hash.is_empty()
        && media.name == name
        && media.size_bytes == size_bytes
        && media.modified_ms == modified_ms
        && media.edge_hash == edge_hash
}
