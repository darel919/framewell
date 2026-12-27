mod container;
mod heif;
mod heif_item;
mod hevc_sei;
mod icc;
mod inflate;
mod orientation;

#[cfg(test)]
mod tests;

use std::io::{Read, Seek, SeekFrom};

use crate::model::ColourSignal;

pub use container::Format;
pub use icc::IccKind;
pub use orientation::oriented;

use container::ItemWindow;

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
    pub hdr_unscanned: bool,
    pub alpha: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interpretation {
    pub space: StillSpace,
    pub base_layer: bool,
    pub notes: Vec<&'static str>,
}

pub fn inspect_path(path: &str) -> Option<StillReport> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut head = Vec::new();
    (&mut file).take(HEAD_BYTES).read_to_end(&mut head).ok()?;
    Some(report(&head, |window| {
        read_window(&mut file, &head, window)
    }))
}

pub fn inspect(head: &[u8]) -> StillReport {
    report(head, |window| window_in(head, window))
}

fn report(head: &[u8], mut item_bytes: impl FnMut(ItemWindow) -> Option<Vec<u8>>) -> StillReport {
    let head = head
        .get(..head.len().min(HEAD_BYTES as usize))
        .unwrap_or_default();
    let mut scan = container::scan(head);
    let mut hdr_unscanned = false;
    if let Some(window) = scan.item_window.take() {
        if item_bytes(window)
            .is_some_and(|bytes| hevc_sei::carries_hdr10_plus(&bytes, window.nal_length_size))
        {
            scan.dynamic_metadata = true;
        } else {
            hdr_unscanned = window.truncated && may_carry_hdr(scan.signal);
        }
    }
    StillReport {
        format: scan.format,
        icc: scan.icc.unwrap_or(IccKind::Missing),
        signal: scan.signal,
        orientation: scan.orientation,
        gain_map: scan.gain_map,
        dynamic_metadata: scan.dynamic_metadata,
        hdr_unscanned,
        alpha: scan.alpha,
    }
}

fn may_carry_hdr(signal: Option<ColourSignal>) -> bool {
    signal.is_none_or(|signal| !matches!(signal.transfer, Some(1 | 13)))
}

fn window_in(head: &[u8], window: ItemWindow) -> Option<Vec<u8>> {
    let start = usize::try_from(window.offset).ok()?;
    head.get(start..start.checked_add(window.length)?)
        .map(<[u8]>::to_vec)
}

fn read_window(file: &mut std::fs::File, head: &[u8], window: ItemWindow) -> Option<Vec<u8>> {
    if let Some(bytes) = window_in(head, window) {
        return Some(bytes);
    }
    file.seek(SeekFrom::Start(window.offset)).ok()?;
    let mut bytes = Vec::with_capacity(window.length);
    file.take(u64::try_from(window.length).ok()?)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}

pub fn hdr_limitation(report: &StillReport) -> Option<&'static str> {
    if report.gain_map {
        return Some("its HDR gain map is not decoded");
    }
    if report.dynamic_metadata {
        return Some("its dynamic HDR metadata is not decoded");
    }
    if report.hdr_unscanned {
        return Some("its HDR metadata may lie beyond the scanned part of the file");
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
    let space = signal_space.unwrap_or(match report.icc {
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
    if report.hdr_unscanned {
        notes.push("HDR metadata may lie beyond the scanned part of the file. Only the SDR base layer is used.");
    }
    let base_layer = report.gain_map
        || report.dynamic_metadata
        || report.hdr_unscanned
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
