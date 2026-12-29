use super::window::Window;
use std::ops::Range;

const MAX_BOX_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone)]
pub struct Atom {
    pub start: u64,
    pub kind: [u8; 4],
    pub payload: Range<u64>,
}

pub fn walk(
    window: &mut Window,
    range: Range<u64>,
    mut visit: impl FnMut(&mut Window, Atom) -> Option<()>,
) -> Option<()> {
    let mut offset = range.start;
    while offset < range.end {
        let atom = atom_at(window, offset, range.end)?;
        offset = atom.payload.end;
        visit(window, atom)?;
    }
    Some(())
}

fn atom_at(window: &mut Window, offset: u64, end: u64) -> Option<Atom> {
    let header = window.read(offset..offset.checked_add(8)?)?;
    let kind = header.get(4..8)?.try_into().ok()?;
    let (header_size, size) = match be32(&header)? {
        0 => (8, end.checked_sub(offset)?),
        1 => {
            let extended = window.read(offset.checked_add(8)?..offset.checked_add(16)?)?;
            (16, u64::from_be_bytes(extended.try_into().ok()?))
        }
        size => (8, u64::from(size)),
    };
    let next = offset.checked_add(size)?;
    if size < header_size || next > end {
        return None;
    }
    Some(Atom {
        start: offset,
        kind,
        payload: offset.checked_add(header_size)?..next,
    })
}

pub fn read(window: &mut Window, range: Range<u64>) -> Option<Vec<u8>> {
    if range.end.checked_sub(range.start)? > MAX_BOX_BYTES {
        return None;
    }
    window.read(range)
}

pub fn be32(data: &[u8]) -> Option<u32> {
    Some(u32::from_be_bytes(data.get(..4)?.try_into().ok()?))
}

pub fn be16(data: &[u8]) -> Option<u16> {
    Some(u16::from_be_bytes(data.get(..2)?.try_into().ok()?))
}

pub fn tail(data: &[u8], offset: usize) -> Option<&[u8]> {
    data.get(offset..)
}
