use super::colour::{Finding, Reason, finding};
use super::delivery::DeliveryTarget;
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
    let source = format!("segment {segment}");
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
        (expected != observed)
            .then(|| finding(field, expected, observed, source.as_str(), Reason::Mismatch))
    })
    .or_else(|| {
        (first.config != next.config).then(|| {
            finding(
                "config",
                "same coded configuration",
                "different coded configuration",
                source.as_str(),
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
        (wanted != code)
            .then(|| finding(field, wanted, code, "Android MediaFormat", Reason::Mismatch))
    })
}

pub fn describe(finding: &Finding) -> String {
    format!(
        "Export held: {} should be {}, but the file has {} ({}). The destination is unchanged.",
        finding.field, finding.expected, finding.observed, finding.source,
    )
}

fn explicit(value: Option<i32>) -> Option<i32> {
    value.filter(|&code| code != 0 && code != -1)
}
