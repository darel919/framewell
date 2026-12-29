use super::boxes::{Atom, be32, read, tail};
use super::window::Window;
use std::ops::Range;

const MAX_SAMPLE_BYTES: usize = 32 * 1024 * 1024;

#[derive(Default)]
pub struct Tables {
    pub offsets: Option<Vec<u64>>,
    pub mapping: Option<Vec<Mapping>>,
    pub sizes: Option<Sizes>,
}

pub struct Mapping {
    first: u32,
    count: u32,
    description: u32,
}

pub struct Sizes {
    uniform: u32,
    count: u32,
    values: Vec<u8>,
}

impl Tables {
    pub fn load(&mut self, window: &mut Window, atom: Atom) -> Option<()> {
        match &atom.kind {
            b"stco" => self.offsets = Some(offsets(&read(window, atom.payload)?, false)?),
            b"co64" => self.offsets = Some(offsets(&read(window, atom.payload)?, true)?),
            b"stsc" => self.mapping = Some(mapping(&read(window, atom.payload)?)?),
            b"stsz" => self.sizes = Some(sizes(read(window, atom.payload)?)?),
            _ => {}
        }
        Some(())
    }

    pub fn inspect(
        self,
        window: &mut Window,
        media_data: &[Range<u64>],
        limit: Option<u32>,
        allow_empty: bool,
        mut visit: impl FnMut(usize, &[u8]) -> Option<()>,
    ) -> Option<u32> {
        let sizes = self.sizes?;
        let offsets = self.offsets?;
        let mapping = self.mapping?;
        if sizes.count == 0 {
            return (allow_empty && offsets.is_empty() && mapping.is_empty()).then_some(0);
        }
        let mut mapping = mapping.into_iter().peekable();
        let mut current = mapping.next()?;
        if current.first != 1 {
            return None;
        }
        let mut index = 0;
        for (chunk, mut offset) in offsets.into_iter().enumerate() {
            if mapping
                .peek()
                .is_some_and(|next| next.first as usize == chunk + 1)
            {
                current = mapping.next()?;
            }
            for _ in 0..current.count {
                if limit.is_some_and(|limit| index >= limit) {
                    return Some(index);
                }
                let size = sizes.at(index)?;
                offset = read_sample(
                    window,
                    media_data,
                    offset,
                    size,
                    &mut visit,
                    current.description,
                )?;
                index += 1;
            }
        }
        (index == sizes.count && mapping.next().is_none()).then_some(index)
    }
}

pub(super) fn read_sample(
    window: &mut Window,
    media_data: &[Range<u64>],
    offset: u64,
    size: usize,
    visit: &mut impl FnMut(usize, &[u8]) -> Option<()>,
    description: u32,
) -> Option<u64> {
    let end = offset.checked_add(size as u64)?;
    if !(1..=MAX_SAMPLE_BYTES).contains(&size)
        || !media_data
            .iter()
            .any(|range| offset >= range.start && end <= range.end)
    {
        return None;
    }
    let bytes = window.read(offset..end)?;
    visit(description.checked_sub(1)? as usize, &bytes)?;
    Some(end)
}

impl Sizes {
    fn at(&self, index: u32) -> Option<usize> {
        if index >= self.count {
            return None;
        }
        let size = if self.uniform > 0 {
            self.uniform
        } else {
            let entry = (index as usize).checked_mul(4)?.checked_add(12)?;
            be32(tail(&self.values, entry)?)?
        };
        usize::try_from(size).ok()
    }
}

fn sizes(bytes: Vec<u8>) -> Option<Sizes> {
    let uniform = be32(tail(&bytes, 4)?)?;
    let count = be32(tail(&bytes, 8)?)?;
    if uniform == 0 && rows(&bytes, 12, 4, count).is_none() {
        return None;
    }
    Some(Sizes {
        uniform,
        count,
        values: bytes,
    })
}

fn rows(
    data: &[u8],
    offset: usize,
    width: usize,
    count: u32,
) -> Option<std::slice::ChunksExact<'_, u8>> {
    let entries = tail(data, offset)?;
    (entries.len() == (count as usize).checked_mul(width)?).then(|| entries.chunks_exact(width))
}

fn offsets(data: &[u8], wide: bool) -> Option<Vec<u64>> {
    let count = be32(tail(data, 4)?)?;
    rows(data, 8, if wide { 8 } else { 4 }, count)?
        .map(|row| {
            if wide {
                Some(u64::from_be_bytes(row.try_into().ok()?))
            } else {
                Some(u64::from(be32(row)?))
            }
        })
        .collect()
}

fn mapping(data: &[u8]) -> Option<Vec<Mapping>> {
    let count = be32(tail(data, 4)?)?;
    rows(data, 8, 12, count)?
        .map(|row| {
            Some(Mapping {
                first: be32(row)?,
                count: be32(tail(row, 4)?)?,
                description: be32(tail(row, 8)?)?,
            })
        })
        .collect()
}
