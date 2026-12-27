use super::colour::{Finding, Reason, Source, finding};
use super::delivery::DeliveryTarget;
#[cfg(any(test, target_os = "android"))]
use super::issue::Reported;
use super::issue::{Hold, Issue};
#[cfg(any(test, target_os = "android"))]
use super::range::ExportRange;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentFormat {
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub standard: Option<i32>,
    pub transfer: Option<i32>,
    pub range: Option<i32>,
    pub profile: Option<i32>,
    #[serde(default)]
    pub config: Vec<Vec<u8>>,
}

pub fn segments_issue(
    segments: &[SegmentFormat],
    target: Option<&DeliveryTarget>,
) -> Option<Finding> {
    let (first, rest) = segments.split_first()?;
    target
        .and_then(|target| final_format_issue(first, target))
        .or_else(|| {
            rest.iter()
                .enumerate()
                .find_map(|(index, next)| cross_segment_issue(first, next, index + 2))
        })
}

pub fn cross_segment_issue(
    first: &SegmentFormat,
    next: &SegmentFormat,
    segment: usize,
) -> Option<Finding> {
    let source = Source::Segment(segment);
    [
        ("width", first.width, next.width),
        ("height", first.height, next.height),
        ("standard", first.standard, next.standard),
        ("transfer", first.transfer, next.transfer),
        ("range", first.range, next.range),
        ("profile", first.profile, next.profile),
    ]
    .into_iter()
    .find_map(|(field, expected, observed)| {
        let (expected, observed) = if matches!(field, "width" | "height") {
            (expected?, observed?)
        } else {
            (explicit(expected)?, explicit(observed)?)
        };
        (expected != observed).then(|| finding(field, expected, observed, source, Reason::Mismatch))
    })
    .or_else(|| {
        (first.config != next.config).then(|| {
            finding(
                "config",
                "sameCodedConfig",
                "differentCodedConfig",
                source,
                Reason::Mismatch,
            )
        })
    })
}

pub fn final_format_issue(format: &SegmentFormat, target: &DeliveryTarget) -> Option<Finding> {
    let required = [
        ("standard", target.android_standard(), format.standard),
        ("transfer", target.android_transfer(), format.transfer),
        ("range", target.android_range(), format.range),
    ];
    required.into_iter().find_map(|(field, wanted, observed)| {
        let code = explicit(observed)?;
        (wanted != code).then(|| {
            finding(
                field,
                wanted,
                code,
                Source::AndroidMediaFormat,
                Reason::Mismatch,
            )
        })
    })
}

pub fn hold(finding: Finding) -> Hold {
    Issue::Delivery { finding }.hold(None, None)
}

#[cfg(any(test, target_os = "android"))]
pub(crate) fn delivery_hold_json(
    finding: Finding,
    range: Option<ExportRange>,
    route: Option<&str>,
) -> Result<String, String> {
    let issue = Issue::Delivery { finding };
    serde_json::to_string(&Reported::of(&issue, range, route)).map_err(|error| error.to_string())
}

fn explicit(value: Option<i32>) -> Option<i32> {
    value.filter(|&code| code != 0 && code != -1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_final_mux_that_drops_a_mandatory_field_names_the_field_values_and_route() {
        let dropped = finding(
            "transfer",
            "pq",
            "unspecified",
            Source::AndroidMediaFormat,
            Reason::Mismatch,
        );
        let json = delivery_hold_json(dropped, None, Some("media3")).expect("hold serializes");
        let value: serde_json::Value = serde_json::from_str(&json).expect("hold parses");
        assert_eq!(value["type"], "delivery");
        assert_eq!(value["hold"]["field"], "transfer");
        assert_eq!(value["hold"]["expected"]["value"], "pq");
        assert_eq!(value["hold"]["observed"]["value"], "unspecified");
        assert_eq!(value["hold"]["route"], "media3");
    }

    #[test]
    fn a_mismatched_segment_reports_its_own_time_range() {
        let mismatch = finding(
            "transfer",
            "pq",
            "hlg",
            Source::Segment(2),
            Reason::Mismatch,
        );
        let range = ExportRange {
            start_us: 2_000_000,
            end_us: 4_000_000,
        };
        let json =
            delivery_hold_json(mismatch, Some(range), Some("opengles")).expect("hold serializes");
        let value: serde_json::Value = serde_json::from_str(&json).expect("hold parses");
        assert_eq!(value["hold"]["range"]["startUs"], 2_000_000);
        assert_eq!(value["hold"]["range"]["endUs"], 4_000_000);
        assert_eq!(value["hold"]["source"]["segment"], 2);
    }
}
