use crate::model::{ColourStandard, ColourTags, ColourTransfer};
use serde::Deserialize;
use std::os::unix::fs::MetadataExt;

pub const CODEC: &str = "video/avc";
pub const SDR_PASS: &str = "sdr-pass/1";
pub const PQ_TO_SDR: &str = "pq-to-sdr/1";
pub const HLG_TO_SDR: &str = "hlg-to-sdr/1";
pub const UNKNOWN: &str = "unknown";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub fingerprint: String,
    pub source: Option<ColourTags>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileRevisionQuery {
    pub path: String,
}

pub fn baked_for(source: Option<ColourTags>) -> &'static str {
    match source {
        Some(ColourTags {
            standard: ColourStandard::Bt709,
            transfer: ColourTransfer::Sdr,
        }) => SDR_PASS,
        Some(ColourTags {
            standard: ColourStandard::Bt2020,
            transfer: ColourTransfer::Pq,
        }) => PQ_TO_SDR,
        Some(ColourTags {
            standard: ColourStandard::Bt2020,
            transfer: ColourTransfer::Hlg,
        }) => HLG_TO_SDR,
        _ => UNKNOWN,
    }
}

pub fn key(fingerprint: &str, source: Option<ColourTags>) -> String {
    format!("{fingerprint}|{}|{CODEC}", baked_for(source))
}

pub fn file_revision(path: &str) -> Result<String, String> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| format!("Proxy file {path} cannot be inspected: {error}"))?;
    if !metadata.is_file() {
        return Err(format!("Proxy file {path} is not a regular file"));
    }
    Ok(format!(
        "{}:{}:{}:{}:{}:{}:{}",
        metadata.len(),
        metadata.mtime(),
        metadata.mtime_nsec(),
        metadata.dev(),
        metadata.ino(),
        metadata.ctime(),
        metadata.ctime_nsec()
    ))
}

#[cfg(test)]
mod tests {
    use super::file_revision;
    use std::fs::{self, FileTimes, OpenOptions};

    #[test]
    fn atomic_replacement_with_matching_size_and_timestamp_changes_revision() {
        let path = std::env::temp_dir().join(format!(
            "framewell-proxy-file-revision-{}.mp4",
            std::process::id()
        ));
        let candidate = path.with_extension("candidate.mp4");
        fs::write(&path, b"proxy-a").expect("write original proxy");
        let timestamp = fs::metadata(&path)
            .expect("original metadata")
            .modified()
            .expect("original modification time");
        fs::write(&candidate, b"proxy-b").expect("write replacement proxy");
        OpenOptions::new()
            .write(true)
            .open(&candidate)
            .expect("open replacement proxy")
            .set_times(FileTimes::new().set_modified(timestamp))
            .expect("preserve modification time");

        let original_revision =
            file_revision(path.to_str().expect("UTF-8 proxy path")).expect("original revision");
        let original_metadata = fs::metadata(&path).expect("original metadata");
        let candidate_metadata = fs::metadata(&candidate).expect("replacement metadata");
        assert_eq!(candidate_metadata.len(), original_metadata.len());
        assert_eq!(
            candidate_metadata.modified().expect("candidate timestamp"),
            timestamp
        );

        fs::rename(&candidate, &path).expect("atomically replace proxy");
        let replacement_metadata = fs::metadata(&path).expect("replacement metadata");
        assert_eq!(replacement_metadata.len(), original_metadata.len());
        assert_eq!(
            replacement_metadata
                .modified()
                .expect("replacement timestamp"),
            timestamp
        );
        let replacement_revision =
            file_revision(path.to_str().expect("UTF-8 proxy path")).expect("replacement revision");
        let _ = fs::remove_file(path);

        assert_ne!(replacement_revision, original_revision);
    }
}
