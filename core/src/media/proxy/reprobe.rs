use crate::model::MediaKind;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub id: String,
    pub kind: MediaKind,
    pub offline: bool,
    pub probed_proxy: Option<String>,
    pub current_proxy: Option<String>,
    pub probed_fingerprint: Option<String>,
    pub current_fingerprint: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub media: Vec<Candidate>,
}

pub fn stale_ids(query: &Query) -> Vec<String> {
    query
        .media
        .iter()
        .filter(|candidate| needs_probe(candidate))
        .map(|candidate| candidate.id.clone())
        .collect()
}

fn needs_probe(candidate: &Candidate) -> bool {
    candidate.kind == MediaKind::Video
        && !candidate.offline
        && (proxy_changed(candidate) || fingerprint_changed(candidate))
}

fn proxy_changed(candidate: &Candidate) -> bool {
    candidate
        .current_proxy
        .as_deref()
        .is_some_and(|current| candidate.probed_proxy.as_deref() != Some(current))
}

fn fingerprint_changed(candidate: &Candidate) -> bool {
    candidate
        .probed_fingerprint
        .as_deref()
        .is_some_and(|probed| candidate.current_fingerprint.as_deref() != Some(probed))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(id: &str, probed: Option<&str>, current: Option<&str>) -> Candidate {
        Candidate {
            id: id.into(),
            kind: MediaKind::Video,
            offline: false,
            probed_proxy: probed.map(Into::into),
            current_proxy: current.map(Into::into),
            probed_fingerprint: None,
            current_fingerprint: None,
        }
    }

    #[test]
    fn a_changed_media_fingerprint_is_reprobed_even_with_the_same_proxy() {
        let mut changed = candidate("changed", Some("same.mp4"), Some("same.mp4"));
        changed.probed_fingerprint = Some("hash-a|100".into());
        changed.current_fingerprint = Some("hash-b|200".into());
        let query = Query {
            media: vec![changed],
        };
        assert_eq!(stale_ids(&query), ["changed"]);
    }

    #[test]
    fn an_unchanged_fingerprint_on_the_same_proxy_is_not_reprobed() {
        let mut unchanged = candidate("unchanged", Some("same.mp4"), Some("same.mp4"));
        unchanged.probed_fingerprint = Some("hash-a|100".into());
        unchanged.current_fingerprint = Some("hash-a|100".into());
        let query = Query {
            media: vec![unchanged],
        };
        assert!(stale_ids(&query).is_empty());
    }

    #[test]
    fn a_replaced_or_newly_verified_proxy_is_reprobed() {
        let query = Query {
            media: vec![
                candidate("replaced", Some("old.mp4"), Some("new.mp4")),
                candidate("first", None, Some("first.mp4")),
                candidate("unchanged", Some("same.mp4"), Some("same.mp4")),
            ],
        };
        assert_eq!(stale_ids(&query), ["replaced", "first"]);
    }

    #[test]
    fn an_in_place_edit_is_reprobed_even_without_a_proxy() {
        let mut edited = candidate("edited", None, None);
        edited.probed_fingerprint = Some("hash-a|100".into());
        edited.current_fingerprint = Some("hash-b|200".into());
        let query = Query {
            media: vec![edited],
        };
        assert_eq!(stale_ids(&query), ["edited"]);
    }

    #[test]
    fn offline_audio_and_removed_proxies_without_an_edit_are_not_reprobed() {
        let mut offline = candidate("offline", None, Some("proxy.mp4"));
        offline.offline = true;
        let mut audio = candidate("audio", None, Some("proxy.mp4"));
        audio.kind = MediaKind::Audio;
        let query = Query {
            media: vec![offline, audio, candidate("gone", Some("old.mp4"), None)],
        };
        assert!(stale_ids(&query).is_empty());
    }
}
