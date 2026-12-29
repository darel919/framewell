use super::icc::{IccKind, identify};
use super::inflate;
use crate::model::ColourSignal;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Scan {
    pub format: Format,
    pub icc: Option<IccKind>,
    pub icc_unscanned: bool,
    pub signal: Option<ColourSignal>,
    pub orientation: u16,
    pub gain_map: bool,
    pub dynamic_metadata: bool,
    pub alpha: bool,
    pub hevc_nal_length_size: Option<usize>,
    pub item_window: Option<ItemWindow>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemWindow {
    pub offset: u64,
    pub length: usize,
    pub nal_length_size: usize,
    pub truncated: bool,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Jpeg,
    Png,
    Heif,
    #[default]
    Other,
}

const JPEG_SOI: [u8; 2] = [0xFF, 0xD8];
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const EXIF_HEADER: &[u8] = b"Exif\0\0";
const XMP_HEADER: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
const ICC_HEADER: &[u8] = b"ICC_PROFILE\0";
const APP1: u8 = 0xE1;
const APP2: u8 = 0xE2;
const SOS: u8 = 0xDA;
const EOI: u8 = 0xD9;
const ORIENTATION_TAG: u16 = 0x0112;
const MAX_PROFILE_BYTES: usize = 4 * 1024 * 1024;

pub fn scan(head: &[u8]) -> Scan {
    if head.starts_with(&JPEG_SOI) {
        scan_jpeg(head)
    } else if truncated_signature(head, &JPEG_SOI) {
        Scan {
            format: Format::Jpeg,
            orientation: 1,
            icc_unscanned: true,
            ..Scan::default()
        }
    } else if head.starts_with(&PNG_SIGNATURE) {
        scan_png(head)
    } else if truncated_signature(head, &PNG_SIGNATURE) {
        Scan {
            format: Format::Png,
            orientation: 1,
            icc_unscanned: true,
            ..Scan::default()
        }
    } else {
        super::heif::scan(head).unwrap_or_default()
    }
}

fn truncated_signature(head: &[u8], signature: &[u8]) -> bool {
    !head.is_empty() && head.len() < signature.len() && signature.starts_with(head)
}

fn scan_jpeg(head: &[u8]) -> Scan {
    let mut scan = Scan {
        format: Format::Jpeg,
        orientation: 1,
        ..Scan::default()
    };
    let mut icc_parts: Vec<(u8, &[u8])> = Vec::new();
    let mut at = 2;
    let mut metadata_complete = false;
    loop {
        if head.get(at..at + 2) == Some([0xFF, EOI].as_slice()) {
            metadata_complete = true;
            break;
        }
        let Some(segment) = jpeg_segment(head, at) else {
            break;
        };
        if segment.next > head.len() {
            break;
        }
        match segment.marker {
            APP1 => read_app1(&mut scan, segment.payload),
            APP2 => {
                if let Some(part) = icc_part(segment.payload) {
                    icc_parts.push(part);
                }
            }
            SOS => {
                metadata_complete = true;
                break;
            }
            _ => {}
        }
        at = segment.next;
    }
    scan.icc_unscanned = !metadata_complete;
    if !icc_parts.is_empty() {
        icc_parts.sort_by_key(|(sequence, _)| *sequence);
        let profile: Vec<u8> = icc_parts
            .iter()
            .flat_map(|(_, data)| data.iter().copied())
            .collect();
        scan.icc = Some(identify(&profile));
    }
    scan
}

struct Segment<'a> {
    marker: u8,
    payload: &'a [u8],
    next: usize,
}

fn jpeg_segment(head: &[u8], at: usize) -> Option<Segment<'_>> {
    if head.get(at) != Some(&0xFF) {
        return None;
    }
    let marker = *head.get(at + 1)?;
    let length = usize::from(u16::from_be_bytes([*head.get(at + 2)?, *head.get(at + 3)?]));
    if length < 2 {
        return None;
    }
    let end = (at + 2 + length).min(head.len());
    let payload = head.get(at + 4..end)?;
    Some(Segment {
        marker,
        payload,
        next: at + 2 + length,
    })
}

fn icc_part(payload: &[u8]) -> Option<(u8, &[u8])> {
    let body = payload.strip_prefix(ICC_HEADER)?;
    let sequence = *body.first()?;
    Some((sequence, body.get(2..)?))
}

fn read_app1(scan: &mut Scan, payload: &[u8]) {
    if let Some(tiff) = payload.strip_prefix(EXIF_HEADER) {
        if let Some(orientation) = exif_orientation(tiff) {
            scan.orientation = orientation;
        }
    } else if let Some(xmp) = payload.strip_prefix(XMP_HEADER) {
        scan.gain_map |= contains_ignore_case(xmp, b"hdrgm:");
        scan.dynamic_metadata |=
            contains_ignore_case(xmp, b"hdr10plus") || contains_ignore_case(xmp, b"st2094");
    }
}

fn exif_orientation(tiff: &[u8]) -> Option<u16> {
    let little = match tiff.get(0..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let ifd = read_u32(tiff, 4, little)? as usize;
    let count = read_u16(tiff, ifd, little)? as usize;
    let orientation = (0..count).find_map(|index| {
        let entry = ifd.checked_add(2)?.checked_add(index.checked_mul(12)?)?;
        if read_u16(tiff, entry, little)? == ORIENTATION_TAG {
            read_u16(tiff, entry.checked_add(8)?, little)
        } else {
            None
        }
    })?;
    Some(if (1..=8).contains(&orientation) {
        orientation
    } else {
        1
    })
}

fn read_u16(data: &[u8], at: usize, little: bool) -> Option<u16> {
    let bytes: [u8; 2] = data.get(at..at.checked_add(2)?)?.try_into().ok()?;
    Some(if little {
        u16::from_le_bytes(bytes)
    } else {
        u16::from_be_bytes(bytes)
    })
}

fn read_u32(data: &[u8], at: usize, little: bool) -> Option<u32> {
    let bytes: [u8; 4] = data.get(at..at.checked_add(4)?)?.try_into().ok()?;
    Some(if little {
        u32::from_le_bytes(bytes)
    } else {
        u32::from_be_bytes(bytes)
    })
}

fn contains_ignore_case(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle))
}

fn scan_png(head: &[u8]) -> Scan {
    let mut scan = Scan {
        format: Format::Png,
        orientation: 1,
        ..Scan::default()
    };
    let mut colour_type = None;
    let mut at = PNG_SIGNATURE.len();
    let mut ihdr_seen = false;
    let mut metadata_complete = false;
    loop {
        let Some(kind) = head.get(at + 4..at + 8) else {
            break;
        };
        if kind == b"IDAT" {
            metadata_complete = ihdr_seen;
            break;
        }
        let Some((kind, data, next)) = png_chunk(head, at) else {
            break;
        };
        match kind {
            b"IHDR" => {
                ihdr_seen = true;
                colour_type = data.get(9).copied();
            }
            b"tRNS" => scan.alpha |= matches!(colour_type, Some(0 | 2 | 3)),
            b"sRGB" => scan.icc = Some(IccKind::Srgb),
            b"iCCP" => scan.icc = Some(png_profile(data)),
            b"IEND" => {
                metadata_complete = true;
                break;
            }
            _ => {}
        }
        at = next;
    }
    scan.icc_unscanned = !metadata_complete;
    scan.alpha |= matches!(colour_type, Some(4 | 6));
    scan
}

fn png_profile(data: &[u8]) -> IccKind {
    inflate_profile(data).map_or(
        IccKind::Unsupported("the compressed PNG ICC profile is damaged or too large"),
        |profile| identify(&profile),
    )
}

fn inflate_profile(data: &[u8]) -> Option<Vec<u8>> {
    let name_end = data.iter().position(|&byte| byte == 0)?;
    let stream = data.get(name_end + 1..)?.strip_prefix(&[0])?;
    inflate::zlib(stream, MAX_PROFILE_BYTES)
}

fn png_chunk(head: &[u8], at: usize) -> Option<(&[u8], &[u8], usize)> {
    let length = read_u32(head, at, false)? as usize;
    let kind = head.get(at + 4..at + 8)?;
    let data_end = at.checked_add(8)?.checked_add(length)?;
    let data = head.get(at + 8..data_end)?;
    Some((kind, data, data_end.checked_add(4)?))
}
