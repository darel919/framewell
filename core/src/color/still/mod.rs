mod container;
mod icc;
mod inflate;
mod orientation;

#[cfg(test)]
mod tests;

use std::io::Read;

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
    let scan = container::scan(head);
    StillReport {
        format: scan.format,
        icc: scan.icc.unwrap_or(IccKind::Missing),
        orientation: scan.orientation,
        gain_map: scan.gain_map,
        dynamic_metadata: scan.dynamic_metadata,
        alpha: scan.alpha,
    }
}

pub fn hdr_limitation(report: &StillReport) -> Option<&'static str> {
    if report.gain_map {
        return Some("its Ultra HDR gain map is not decoded");
    }
    if report.dynamic_metadata {
        return Some("its dynamic HDR metadata is not decoded");
    }
    match report.icc {
        IccKind::Unsupported(reason) => Some(reason),
        IccKind::Missing | IccKind::Srgb | IccKind::DisplayP3 => None,
    }
}

pub fn interpret(report: &StillReport) -> Interpretation {
    let mut notes = Vec::new();
    let space = match report.icc {
        IccKind::DisplayP3 => StillSpace::DisplayP3,
        IccKind::Srgb => StillSpace::Srgb,
        IccKind::Missing => {
            notes.push("The still has no colour profile. It is read as sRGB.");
            StillSpace::Srgb
        }
        IccKind::Unsupported(reason) => {
            notes.push(reason);
            notes.push("The still is read as its sRGB base layer.");
            StillSpace::Srgb
        }
    };
    if report.gain_map {
        notes.push("The Ultra HDR gain map is ignored. Only the SDR base layer is used.");
    }
    if report.dynamic_metadata {
        notes.push("Dynamic HDR metadata is ignored. Only the base layer is used.");
    }
    let base_layer =
        report.gain_map || report.dynamic_metadata || matches!(report.icc, IccKind::Unsupported(_));
    Interpretation {
        space,
        base_layer,
        notes,
    }
}
