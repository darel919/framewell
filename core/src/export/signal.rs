use super::bitstream::Signal;
use super::colour::{AndroidFormat, Finding, Reason, finding};
use super::delivery::DeliveryTarget;
use super::mp4::SampleDescription;

pub fn colour_issue(
    target: &DeliveryTarget,
    track: &SampleDescription,
    android: Option<&AndroidFormat>,
) -> Option<Finding> {
    if let Some(code) = android.and_then(|raw| raw.range)
        && !matches!(code, -1..=2)
    {
        return Some(finding(
            "range",
            signal_name("range", u16::from(target.full_range)),
            code,
            "Android MediaFormat",
            Reason::Unsupported,
        ));
    }
    let android = android.map(android_signal).unwrap_or_default();
    let required = target.require_container_colour;
    signal_fields(target)
        .into_iter()
        .find_map(|(field, expected, read)| {
            colour_field(field, expected, read, track, &android, required)
        })
}

pub(super) type ReadSignal = fn(&Signal) -> Option<u16>;

pub(super) fn signal_fields(target: &DeliveryTarget) -> [(&'static str, u16, ReadSignal); 4] {
    [
        ("primaries", u16::from(target.primaries), |s: &Signal| {
            s.primaries
        }),
        ("transfer", u16::from(target.transfer), |s: &Signal| {
            s.transfer
        }),
        ("matrix", u16::from(target.matrix), |s: &Signal| s.matrix),
        ("range", u16::from(target.full_range), |s: &Signal| {
            s.full_range.map(u16::from)
        }),
    ]
}

fn colour_field(
    field: &'static str,
    expected: u16,
    read: ReadSignal,
    track: &SampleDescription,
    android: &Signal,
    required: bool,
) -> Option<Finding> {
    let container = track
        .container_colour
        .iter()
        .filter_map(read)
        .map(|code| ("container", code));
    let bitstream = track
        .headers
        .iter()
        .filter_map(|header| read(&header.signal))
        .map(|code| ("bitstream", code));
    let platform = read(android)
        .into_iter()
        .map(|code| ("Android MediaFormat", code));
    let evidence: Vec<_> = container.chain(bitstream).chain(platform).collect();
    let explicit = |code| field == "range" || code != 2;
    let mut signalled = evidence.iter().copied().filter(|&(_, code)| explicit(code));
    let first = signalled.next();
    if let Some((source, value)) = first
        && let Some((other, contradictory)) = signalled.find(|&(_, code)| code != value)
    {
        return Some(finding(
            field,
            signal_name(field, expected),
            format!(
                "{source}: {}; {other}: {}",
                signal_name(field, value),
                signal_name(field, contradictory)
            ),
            format!("{source}, {other}"),
            Reason::Contradictory,
        ));
    }
    if let Some((source, code)) = first
        && code != expected
    {
        let reason = if code == u16::MAX {
            Reason::Unsupported
        } else {
            Reason::Mismatch
        };
        return Some(finding(
            field,
            signal_name(field, expected),
            signal_name(field, code),
            source,
            reason,
        ));
    }
    let source = if required {
        "container"
    } else {
        "container or bitstream"
    };
    let authoritative = evidence.iter().any(|&(source, code)| {
        explicit(code) && (source == "container" || (!required && source == "bitstream"))
    });
    if authoritative {
        return None;
    }
    let unspecified = evidence
        .iter()
        .any(|&(actual, code)| !explicit(code) && (actual == "container" || !required));
    let (observed, reason) = if unspecified {
        ("unspecified", Reason::Unspecified)
    } else {
        ("unavailable", Reason::Missing)
    };
    Some(finding(
        field,
        signal_name(field, expected),
        observed,
        source,
        reason,
    ))
}

pub(super) fn android_signal(raw: &AndroidFormat) -> Signal {
    Signal {
        primaries: android_code(raw.standard, &[(1, 1), (2, 5), (4, 6), (6, 9), (7, 12)]),
        transfer: android_code(raw.transfer, &[(3, 1), (6, 16), (7, 18)]),
        matrix: None,
        full_range: match raw.range {
            Some(1) => Some(true),
            Some(2) => Some(false),
            _ => None,
        },
    }
}

fn android_code(raw: Option<i32>, codes: &[(i32, u16)]) -> Option<u16> {
    raw.filter(|&code| code != 0 && code != -1).map(|code| {
        codes
            .iter()
            .find(|&&(known, _)| code == known)
            .map_or(u16::MAX, |&(_, mapped)| mapped)
    })
}

pub(super) fn signal_name(field: &str, code: u16) -> String {
    match (field, code) {
        ("primaries" | "matrix", 1) => "BT.709".to_owned(),
        ("primaries", 9) => "BT.2020".to_owned(),
        ("matrix", 9) => "BT.2020 non-constant luminance".to_owned(),
        ("transfer", 1) => "BT.709 SDR".to_owned(),
        ("transfer", 16) => "PQ".to_owned(),
        ("transfer", 18) => "HLG".to_owned(),
        ("range", 0) => "limited".to_owned(),
        ("range", 1) => "full".to_owned(),
        _ => code.to_string(),
    }
}
