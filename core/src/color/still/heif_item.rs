use super::container::ItemWindow;

const MAX_ITEMS: u64 = 4_096;
const MAX_EXTENTS: usize = 16_384;
const SEI_WINDOW_BYTES: u64 = 4 * 1024 * 1024;
const HVCC_LENGTH_SIZE_INDEX: usize = 21;

#[derive(Clone, Copy)]
struct Extent {
    offset: u64,
    length: u64,
}

pub fn hevc_nal_length_size(config: &[u8]) -> Option<usize> {
    if config.first() != Some(&1) {
        return None;
    }
    let flags = *config.get(HVCC_LENGTH_SIZE_INDEX)?;
    Some(usize::from(flags & 0b11) + 1)
}

pub fn primary_window(iloc: &[u8], primary: u32, nal_length_size: usize) -> Option<ItemWindow> {
    let extent = primary_extent(iloc, primary)?;
    let length = usize::try_from(extent.length.min(SEI_WINDOW_BYTES)).ok()?;
    (length > 0).then_some(ItemWindow {
        offset: extent.offset,
        length,
        nal_length_size,
        truncated: extent.length > SEI_WINDOW_BYTES,
    })
}

fn primary_extent(iloc: &[u8], primary: u32) -> Option<Extent> {
    let version = *iloc.first()?;
    if version > 2 {
        return None;
    }
    let [offset_bits, base_bits]: [u8; 2] = iloc.get(4..6)?.try_into().ok()?;
    let offset_size = field_size(offset_bits >> 4)?;
    let length_size = field_size(offset_bits & 0x0f)?;
    let base_offset_size = field_size(base_bits >> 4)?;
    let index_size = if version > 0 {
        field_size(base_bits & 0x0f)?
    } else {
        0
    };
    let id_size = if version < 2 { 2 } else { 4 };
    let mut at = 6;
    let count = take(iloc, &mut at, id_size)?;
    if count > MAX_ITEMS {
        return None;
    }
    let mut extents_seen = 0usize;
    for _ in 0..count {
        let item = take(iloc, &mut at, id_size)?;
        let method = if version > 0 {
            take(iloc, &mut at, 2)? & 0x0f
        } else {
            0
        };
        let reference = take(iloc, &mut at, 2)?;
        let base = take(iloc, &mut at, base_offset_size)?;
        let extents = take(iloc, &mut at, 2)?;
        for _ in 0..extents {
            extents_seen += 1;
            if extents_seen > MAX_EXTENTS {
                return None;
            }
            take(iloc, &mut at, index_size)?;
            let offset = take(iloc, &mut at, offset_size)?;
            let length = take(iloc, &mut at, length_size)?;
            if item == u64::from(primary) && method == 0 && reference == 0 {
                return Some(Extent {
                    offset: base.checked_add(offset)?,
                    length,
                });
            }
        }
    }
    None
}

fn field_size(bits: u8) -> Option<usize> {
    match bits {
        0 => Some(0),
        4 => Some(4),
        8 => Some(8),
        _ => None,
    }
}

fn take(data: &[u8], at: &mut usize, size: usize) -> Option<u64> {
    let bytes = data.get(*at..at.checked_add(size)?)?;
    *at += size;
    Some(
        bytes
            .iter()
            .fold(0u64, |value, byte| (value << 8) | u64::from(*byte)),
    )
}
