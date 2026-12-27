use super::bitstream::Signal;
use super::colour::{AndroidFormat, FieldValue, Finding, Reason, Source, finding};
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
            signal_value("range", u16::from(target.full_range)),
            code,
            Source::AndroidMediaFormat,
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

pub(super) fn decoded_colour_issue(
    target: &DeliveryTarget,
    raw: &AndroidFormat,
) -> Option<Finding> {
    if let Some(code) = raw.range
        && !matches!(code, -1..=2)
    {
        return Some(finding(
            "range",
            signal_value("range", u16::from(target.full_range)),
            code,
            Source::Decoder,
            Reason::Unsupported,
        ));
    }
    let observed = android_signal(raw);
    signal_fields(target)
        .into_iter()
        .find_map(|(field, expected, read)| {
            let observed = read(&observed)?;
            if field != "range" && observed == 2 {
                return None;
            }
            if observed == expected {
                return None;
            }
            let reason = if observed == u16::MAX {
                Reason::Unsupported
            } else {
                Reason::Mismatch
            };
            Some(finding(
                field,
                signal_value(field, expected),
                signal_value(field, observed),
                Source::Decoder,
                reason,
            ))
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
        .map(|code| (Source::Container, code));
    let bitstream = track
        .headers
        .iter()
        .filter_map(|header| read(&header.signal))
        .map(|code| (Source::Bitstream, code));
    let platform = read(android)
        .into_iter()
        .map(|code| (Source::AndroidMediaFormat, code));
    let evidence: Vec<_> = container.chain(bitstream).chain(platform).collect();
    let explicit = |code| field == "range" || code != 2;
    let mut signalled = evidence.iter().copied().filter(|&(_, code)| explicit(code));
    let first = signalled.next();
    if let Some((source, value)) = first
        && let Some((other_source, other)) = signalled.find(|&(_, code)| code != value)
    {
        let (source, observed) = if value == expected {
            (other_source, other)
        } else {
            (source, value)
        };
        return Some(finding(
            field,
            signal_value(field, expected),
            signal_value(field, observed),
            source,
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
            signal_value(field, expected),
            signal_value(field, code),
            source,
            reason,
        ));
    }
    let source = if required {
        Source::Container
    } else {
        Source::ContainerOrBitstream
    };
    let authoritative = evidence.iter().any(|&(origin, code)| {
        explicit(code)
            && (origin == Source::Container || (!required && origin == Source::Bitstream))
    });
    if authoritative {
        return None;
    }
    let unspecified = evidence
        .iter()
        .any(|&(origin, code)| !explicit(code) && (origin == Source::Container || !required));
    let (observed, reason) = if unspecified {
        ("unspecified", Reason::Unspecified)
    } else {
        ("unavailable", Reason::Missing)
    };
    Some(finding(
        field,
        signal_value(field, expected),
        observed,
        source,
        reason,
    ))
}

pub(super) fn android_signal(raw: &AndroidFormat) -> Signal {
    Signal {
        primaries: android_code(
            raw.standard,
            &[(0, 2), (1, 1), (2, 5), (4, 6), (6, 9), (7, 9)],
        ),
        transfer: android_code(raw.transfer, &[(0, 2), (3, 1), (6, 16), (7, 18)]),
        matrix: android_code(
            raw.standard,
            &[(0, 2), (1, 1), (2, 5), (4, 6), (6, 9), (7, 10)],
        ),
        full_range: match raw.range {
            Some(1) => Some(true),
            Some(2) => Some(false),
            _ => None,
        },
    }
}

fn android_code(raw: Option<i32>, codes: &[(i32, u16)]) -> Option<u16> {
    raw.filter(|&code| code != -1).map(|code| {
        codes
            .iter()
            .find(|&&(known, _)| code == known)
            .map_or(u16::MAX, |&(_, mapped)| mapped)
    })
}

pub(super) fn signal_value(field: &str, code: u16) -> FieldValue {
    match (field, code) {
        ("primaries" | "matrix", 1) => FieldValue::Code("bt709"),
        ("primaries", 9) => FieldValue::Code("bt2020"),
        ("matrix", 9) => FieldValue::Code("bt2020Ncl"),
        ("transfer", 1) => FieldValue::Code("sdr"),
        ("transfer", 16) => FieldValue::Code("pq"),
        ("transfer", 18) => FieldValue::Code("hlg"),
        ("range", 0) => FieldValue::Code("limited"),
        ("range", 1) => FieldValue::Code("full"),
        ("primaries" | "transfer" | "matrix", 2) => FieldValue::Code("unspecified"),
        _ => FieldValue::Number(i64::from(code)),
    }
}

pub(super) fn signal_name(field: &str, code: u16) -> String {
    match signal_value(field, code) {
        FieldValue::Code(value) => value.to_owned(),
        FieldValue::Number(value) => value.to_string(),
        FieldValue::Text(value) => value,
    }
}
