use super::ContentLight;
use crate::export::colour::{AndroidFormat, Finding, Reason, finding};
use crate::export::mp4::SampleDescription;

pub fn metadata_issue(
    track: &SampleDescription,
    android: Option<&AndroidFormat>,
    expected: Option<ContentLight>,
) -> Option<Finding> {
    if track.hdr_metadata {
        return Some(unverified_metadata());
    }
    match (expected, track.content_light) {
        (Some(expected), Some(observed)) if expected == observed => None,
        (Some(expected), observed) => Some(light_mismatch(expected, observed)),
        (None, Some(observed)) => Some(finding(
            "contentLight",
            "omit unverified light level",
            observed.describe(),
            "encoded video",
            Reason::Unsupported,
        )),
        (None, None) => android
            .is_some_and(|raw| raw.hdr_static)
            .then(unverified_metadata),
    }
}

fn light_mismatch(expected: ContentLight, observed: Option<ContentLight>) -> Finding {
    match observed {
        Some(observed) => finding(
            "contentLight",
            expected.describe(),
            observed.describe(),
            "encoded video",
            Reason::Mismatch,
        ),
        None => finding(
            "contentLight",
            expected.describe(),
            "absent",
            "encoded video",
            Reason::Missing,
        ),
    }
}

fn unverified_metadata() -> Finding {
    finding(
        "hdrMetadata",
        "omit unverified metadata",
        "metadata present",
        "encoded video",
        Reason::Unsupported,
    )
}
