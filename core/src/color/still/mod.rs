mod container;
mod heif;
mod icc;
mod inflate;
mod orientation;

#[cfg(test)]
mod tests;

use std::io::Read;

use crate::model::ColourSignal;

pub use container::Format;
pub use icc::IccKind;
pub use orientation::oriented;

pub const HEAD_BYTES: u64 = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StillSpace {
    Srgb,
    DisplayP3,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StillReport {
    pub format: Format,
    pub icc: IccKind,
    pub signal: Option<ColourSignal>,
    pub orientation: u16,
    pub gain_map: bool,
    pub dynamic_metadata: bool,
    pub alpha: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interpretation {
    pub space: StillSpace,
    pub base_layer: bool,
    pub notes: Vec<&'static str>,
}

pub fn inspect_path(path: &str) -> Option<StillReport> {
    let mut head = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(HEAD_BYTES)
        .read_to_end(&mut head)
        .ok()?;
    Some(inspect(&head))
}

pub fn inspect(head: &[u8]) -> StillReport {
    let head = head
        .get(..head.len().min(HEAD_BYTES as usize))
        .unwrap_or_default();
    let scan = container::scan(head);
    StillReport {
        format: scan.format,
        icc: scan.icc.unwrap_or(IccKind::Missing),
        signal: scan.signal,
        orientation: scan.orientation,
        gain_map: scan.gain_map,
        dynamic_metadata: scan.dynamic_metadata,
        alpha: scan.alpha,
    }
}

pub fn hdr_limitation(report: &StillReport) -> Option<&'static str> {
    if report.gain_map {
        return Some("its HDR gain map is not decoded");
    }
    if report.dynamic_metadata {
        return Some("its dynamic HDR metadata is not decoded");
    }
    if report
        .signal
        .is_some_and(|signal| signal_space(signal).is_none())
    {
        return Some("its HEIF colour signal is unsupported or uses an HDR transfer");
    }
    match report.icc {
        IccKind::Unsupported(reason) => Some(reason),
        IccKind::Missing | IccKind::Srgb | IccKind::DisplayP3 => None,
    }
}

pub fn interpret(report: &StillReport) -> Interpretation {
    let mut notes = Vec::new();
    let signal_space = report.signal.and_then(signal_space);
    let unsupported_signal = report.signal.is_some() && signal_space.is_none();
    let space = signal_space.unwrap_or_else(|| match report.icc {
        IccKind::DisplayP3 => StillSpace::DisplayP3,
        IccKind::Srgb | IccKind::Missing | IccKind::Unsupported(_) => StillSpace::Srgb,
    });
    if report.signal.is_none() {
        match report.icc {
            IccKind::Missing => notes.push("The still has no colour profile. It is read as sRGB."),
            IccKind::Unsupported(reason) => {
                notes.push(reason);
                notes.push("The still is read as its sRGB base layer.");
            }
            IccKind::Srgb | IccKind::DisplayP3 => {}
        }
    } else if unsupported_signal {
        notes.push("The HEIF colour signal is HDR or unsupported. It is not decoded as HDR.");
    }
    if report.gain_map {
        notes.push("The HDR gain map is ignored. Only the SDR base layer is used.");
    }
    if report.dynamic_metadata {
        notes.push("Dynamic HDR metadata is ignored. Only the base layer is used.");
    }
    let base_layer = report.gain_map
        || report.dynamic_metadata
        || unsupported_signal
        || matches!(report.icc, IccKind::Unsupported(_));
    Interpretation {
        space,
        base_layer,
        notes,
    }
}

fn signal_space(signal: ColourSignal) -> Option<StillSpace> {
    if !matches!(signal.transfer, Some(1 | 13)) {
        return None;
    }
    match signal.primaries {
        Some(1) => Some(StillSpace::Srgb),
        Some(12) => Some(StillSpace::DisplayP3),
        _ => None,
    }
}
