use super::container::{Format, Scan};
use super::heif_item::{hevc_nal_length_size, primary_window};
use super::icc::{IccKind, identify};
use crate::model::ColourSignal;

const MAX_BOXES: usize = 32_768;
const MAX_PROPERTIES: usize = 4_096;
const MAX_ITEMS: usize = 4_096;
const MAX_ASSOCIATIONS: usize = 16_384;
const MAX_PROFILE_BYTES: usize = 256 * 1024;
const UNSUPPORTED_HEIF: &str = "the HEIF primary item colour information is unavailable";
const UNSUPPORTED_COLOUR: &str = "the HEIF primary item colour information is unsupported";
const GAIN_MAP_TYPE: &[u8] = b"gainmap";

#[derive(Clone, Copy)]
struct BoxView<'a> {
    kind: [u8; 4],
    data: &'a [u8],
}

#[derive(Clone, Copy)]
struct Property<'a> {
    kind: [u8; 4],
    data: &'a [u8],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Colour {
    Icc(IccKind),
    Signal(ColourSignal),
    Unsupported,
}

pub fn scan(head: &[u8]) -> Option<Scan> {
    let mut at = 0;
    let mut boxes = 0;
    let mut heif = false;
    let mut meta = None;
    while at < head.len() {
        boxes += 1;
        if boxes > MAX_BOXES {
            break;
        }
        let Some((atom, next)) = box_at(head, at, head.len()) else {
            break;
        };
        match &atom.kind {
            b"ftyp" => heif |= is_heif_brand(atom.data),
            b"meta" => meta = Some(atom.data),
            _ => {}
        }
        at = next;
        if heif && meta.is_some() {
            break;
        }
    }
    if !heif {
        return None;
    }
    let mut scan = Scan {
        format: Format::Heif,
        ..Scan::default()
    };
    if meta.is_none_or(|data| primary_colour(data, &mut scan).is_none()) {
        scan.icc = Some(IccKind::Unsupported(UNSUPPORTED_HEIF));
    }
    Some(scan)
}

fn is_heif_brand(data: &[u8]) -> bool {
    if data.len() < 8 || !(data.len() - 8).is_multiple_of(4) {
        return false;
    }
    [data.get(..4), data.get(8..)]
        .into_iter()
        .flatten()
        .any(|brands| {
            brands.as_chunks::<4>().0.iter().any(|brand| {
                matches!(
                    brand,
                    b"heic" | b"heix" | b"hevc" | b"hevx" | b"mif1" | b"msf1" | b"heim" | b"heis"
                )
            })
        })
}

fn primary_colour(meta: &[u8], scan: &mut Scan) -> Option<()> {
    let children = meta.get(4..)?;
    let mut primary = None;
    let mut properties = None;
    let mut location = None;
    walk_boxes(children, 0, children.len(), |atom| {
        match &atom.kind {
            b"pitm" if primary.is_none() => primary = Some(primary_id(atom.data)?),
            b"iprp" if properties.is_none() => properties = Some(atom.data),
            b"iloc" if location.is_none() => location = Some(atom.data),
            b"pitm" | b"iprp" => return None,
            _ => {}
        }
        Some(())
    })?;
    let primary = primary?;
    if let Some(properties) = properties {
        let table = property_table(properties)?;
        let mut colour = None;
        let mut conflict = false;
        walk_boxes(properties, 0, properties.len(), |atom| {
            if &atom.kind == b"ipma" {
                associate(atom.data, &table, primary, &mut colour, &mut conflict, scan)?;
            }
            Some(())
        })?;
        if conflict {
            scan.icc = Some(IccKind::Unsupported(UNSUPPORTED_COLOUR));
        } else if let Some(colour) = colour {
            apply_colour(colour, scan);
        }
    }
    scan.item_window = location
        .zip(scan.hevc_nal_length_size)
        .and_then(|(location, length)| primary_window(location, primary, length));
    Some(())
}

fn primary_id(data: &[u8]) -> Option<u32> {
    let version = *data.first()?;
    if data.get(1..4)? != [0, 0, 0] {
        return None;
    }
    match version {
        0 => Some(u32::from(be16(data, 4)?)),
        1 => be32(data, 4),
        _ => None,
    }
}

fn property_table(iprp: &[u8]) -> Option<Vec<Property<'_>>> {
    let mut ipco = None;
    walk_boxes(iprp, 0, iprp.len(), |atom| {
        if &atom.kind == b"ipco" {
            if ipco.is_some() {
                return None;
            }
            ipco = Some(atom.data);
        }
        Some(())
    })?;
    let Some(ipco) = ipco else {
        return Some(Vec::new());
    };
    let mut table = Vec::new();
    walk_boxes(ipco, 0, ipco.len(), |atom| {
        if table.len() >= MAX_PROPERTIES {
            return None;
        }
        table.push(Property {
            kind: atom.kind,
            data: atom.data,
        });
        Some(())
    })?;
    Some(table)
}

fn associate(
    data: &[u8],
    properties: &[Property<'_>],
    primary: u32,
    colour: &mut Option<Colour>,
    conflict: &mut bool,
    scan: &mut Scan,
) -> Option<()> {
    let version = *data.first()?;
    let flags = be24(data, 1)?;
    if version > 1 || flags & !1 != 0 {
        return None;
    }
    let wide = flags & 1 != 0;
    let entries = be32(data, 4)?;
    if entries > MAX_ITEMS as u32 {
        return None;
    }
    let mut at = 8;
    let mut associations = 0usize;
    for _ in 0..entries {
        let item = if version == 0 {
            u32::from(be16(data, at)?)
        } else {
            be32(data, at)?
        };
        at = at.checked_add(if version == 0 { 2 } else { 4 })?;
        let count = usize::from(*data.get(at)?);
        at = at.checked_add(1)?;
        associations = associations.checked_add(count)?;
        if associations > MAX_ASSOCIATIONS {
            return None;
        }
        for _ in 0..count {
            let index = if wide {
                usize::from(be16(data, at)? & 0x7fff)
            } else {
                usize::from(*data.get(at)? & 0x7f)
            };
            at = at.checked_add(if wide { 2 } else { 1 })?;
            if index == 0 {
                continue;
            }
            let property = properties.get(index.checked_sub(1)?)?;
            if item == primary && &property.kind == b"colr" {
                record_colour(parse_colour(property.data), colour, conflict);
            }
            if item == primary && is_dolby_vision(&property.kind) {
                scan.dynamic_metadata = true;
            }
            if item == primary && &property.kind == b"hvcC" {
                scan.hevc_nal_length_size = hevc_nal_length_size(property.data);
            }
            if &property.kind == b"auxC" && is_gain_map(property.data) {
                scan.gain_map = true;
            }
        }
    }
    (at == data.len()).then_some(())
}

fn parse_colour(data: &[u8]) -> Colour {
    match data.get(..4) {
        Some(b"nclx") => parse_nclx(data).map_or(Colour::Unsupported, Colour::Signal),
        Some(b"prof" | b"rICC") => {
            let Some(profile) = data
                .get(4..)
                .filter(|profile| !profile.is_empty() && profile.len() <= MAX_PROFILE_BYTES)
            else {
                return Colour::Unsupported;
            };
            Colour::Icc(identify(profile))
        }
        Some(_) | None => Colour::Unsupported,
    }
}

fn parse_nclx(data: &[u8]) -> Option<ColourSignal> {
    if data.len() != 11 {
        return None;
    }
    Some(ColourSignal {
        primaries: Some(be16(data, 4)?),
        transfer: Some(be16(data, 6)?),
        matrix: Some(be16(data, 8)?),
        full_range: Some(*data.get(10)? & 0x80 != 0),
    })
}

fn record_colour(candidate: Colour, current: &mut Option<Colour>, conflict: &mut bool) {
    match current {
        None => *current = Some(candidate),
        Some(existing) if *existing == candidate => {}
        Some(_) => *conflict = true,
    }
}

fn apply_colour(colour: Colour, scan: &mut Scan) {
    match colour {
        Colour::Icc(icc) => scan.icc = Some(icc),
        Colour::Signal(signal) => scan.signal = Some(signal),
        Colour::Unsupported => scan.icc = Some(IccKind::Unsupported(UNSUPPORTED_COLOUR)),
    }
}

fn is_dolby_vision(kind: &[u8; 4]) -> bool {
    matches!(kind, b"dvcC" | b"dvvC")
}

fn is_gain_map(data: &[u8]) -> bool {
    data.get(4..)
        .and_then(|kind| kind.split(|byte| *byte == 0).next())
        .is_some_and(|kind| {
            kind.windows(GAIN_MAP_TYPE.len())
                .any(|window| window.eq_ignore_ascii_case(GAIN_MAP_TYPE))
        })
}

fn walk_boxes<'a>(
    data: &'a [u8],
    mut at: usize,
    end: usize,
    mut visit: impl FnMut(BoxView<'a>) -> Option<()>,
) -> Option<()> {
    let mut count = 0;
    while at < end {
        count += 1;
        if count > MAX_BOXES {
            return None;
        }
        let (atom, next) = box_at(data, at, end)?;
        at = next;
        visit(atom)?;
    }
    (at == end).then_some(())
}

fn box_at(data: &[u8], at: usize, end: usize) -> Option<(BoxView<'_>, usize)> {
    let header = data.get(at..at.checked_add(8)?)?;
    let kind: [u8; 4] = header.get(4..8)?.try_into().ok()?;
    let (header_size, size) = match be32(header, 0)? {
        0 => (8usize, end.checked_sub(at)?),
        1 => (
            16usize,
            usize::try_from(u64::from_be_bytes(
                data.get(at.checked_add(8)?..at.checked_add(16)?)?
                    .try_into()
                    .ok()?,
            ))
            .ok()?,
        ),
        size => (8, usize::try_from(size).ok()?),
    };
    if size < header_size {
        return None;
    }
    let next = at.checked_add(size)?;
    if next > end {
        return None;
    }
    let start = at.checked_add(header_size)?;
    Some((
        BoxView {
            kind,
            data: data.get(start..next)?,
        },
        next,
    ))
}

fn be16(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(
        data.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}

fn be24(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(3)?)?;
    Some(
        (u32::from(*bytes.first()?) << 16)
            | (u32::from(*bytes.get(1)?) << 8)
            | u32::from(*bytes.get(2)?),
    )
}

fn be32(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(
        data.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}
