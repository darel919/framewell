use crate::model::{ColourSignal, SourceColorEvidence};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FactStatus {
    Missing,
    Unspecified,
    Unsupported,
    Contradictory,
    Consistent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Provenance {
    Container,
    Codec,
    AndroidFormat,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fact<T> {
    pub status: FactStatus,
    pub value: Option<T>,
    pub observations: Vec<(Provenance, T)>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalFacts {
    pub primaries: Fact<u16>,
    pub transfer: Fact<u16>,
    pub matrix: Fact<u16>,
    pub full_range: Fact<bool>,
}

impl SignalFacts {
    pub fn from_evidence(evidence: Option<&SourceColorEvidence>) -> Self {
        let sources = evidence
            .into_iter()
            .flat_map(observed_signals)
            .collect::<Vec<_>>();
        Self {
            primaries: fact(&sources, |s| s.primaries, cicp(&[1, 5, 6, 9, 12])),
            transfer: fact(&sources, |s| s.transfer, cicp(&[1, 6, 13, 14, 15, 16, 18])),
            matrix: fact(&sources, |s| s.matrix, cicp(&[0, 1, 5, 6, 9])),
            full_range: fact(&sources, |s| s.full_range, |_| FactStatus::Consistent),
        }
    }
}

fn observed_signals(
    evidence: &SourceColorEvidence,
) -> impl Iterator<Item = (Provenance, ColourSignal)> + '_ {
    let container = evidence
        .container
        .iter()
        .map(|o| (Provenance::Container, o.signal));
    let codec = evidence.codec.iter().map(|o| (Provenance::Codec, o.signal));
    let android = evidence
        .android_format
        .iter()
        .map(|o| (Provenance::AndroidFormat, o.signal));
    container.chain(codec).chain(android)
}

fn cicp(supported: &[u16]) -> impl Fn(u16) -> FactStatus + '_ {
    move |value| match value {
        2 => FactStatus::Unspecified,
        _ if supported.contains(&value) => FactStatus::Consistent,
        _ => FactStatus::Unsupported,
    }
}

fn fact<T: Copy + Eq>(
    sources: &[(Provenance, ColourSignal)],
    read: impl Fn(ColourSignal) -> Option<T>,
    classify: impl Fn(T) -> FactStatus,
) -> Fact<T> {
    let observations: Vec<_> = sources
        .iter()
        .filter_map(|&(source, signal)| read(signal).map(|value| (source, value)))
        .collect();
    let mut known = observations
        .iter()
        .map(|(_, value)| *value)
        .filter(|value| classify(*value) != FactStatus::Unspecified);
    let (status, value) = match known.next() {
        Some(first) if known.any(|value| value != first) => (FactStatus::Contradictory, None),
        Some(first) => {
            let status = classify(first);
            (status, (status == FactStatus::Consistent).then_some(first))
        }
        None if observations.is_empty() => (FactStatus::Missing, None),
        None => (FactStatus::Unspecified, None),
    };
    Fact {
        status,
        value,
        observations,
    }
}
