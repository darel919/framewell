const PREFIX_SEI: u8 = 39;
const SUFFIX_SEI: u8 = 40;
const USER_DATA_REGISTERED_ITU_T_T35: usize = 4;
const HDR10_PLUS_T35: [u8; 6] = [0xB5, 0x00, 0x3C, 0x00, 0x01, 0x04];
const MAX_NAL_UNITS: usize = 4_096;

pub fn carries_hdr10_plus(window: &[u8], nal_length_size: usize) -> bool {
    let mut at = 0;
    for _ in 0..MAX_NAL_UNITS {
        let Some(nal) = next_nal(window, &mut at, nal_length_size) else {
            return false;
        };
        let Some(payload) = nal.get(2..) else {
            continue;
        };
        if is_sei(nal) && sei_carries_hdr10_plus(&unescape(payload)) {
            return true;
        }
    }
    false
}

fn next_nal<'a>(window: &'a [u8], at: &mut usize, length_size: usize) -> Option<&'a [u8]> {
    let start = at.checked_add(length_size)?;
    let length = window
        .get(*at..start)?
        .iter()
        .fold(0usize, |value, byte| (value << 8) | usize::from(*byte));
    let end = start.checked_add(length)?;
    let nal = window.get(start..end)?;
    *at = end;
    Some(nal)
}

fn is_sei(nal: &[u8]) -> bool {
    nal.first()
        .is_some_and(|header| matches!((*header >> 1) & 0x3f, PREFIX_SEI | SUFFIX_SEI))
}

fn sei_carries_hdr10_plus(mut sei: &[u8]) -> bool {
    while sei.len() >= 2 {
        let Some((payload_type, rest)) = read_extended(sei) else {
            return false;
        };
        let Some((payload_size, rest)) = read_extended(rest) else {
            return false;
        };
        let Some(payload) = rest.get(..payload_size) else {
            return false;
        };
        if payload_type == USER_DATA_REGISTERED_ITU_T_T35 && payload.starts_with(&HDR10_PLUS_T35) {
            return true;
        }
        let Some(next) = rest.get(payload_size..) else {
            return false;
        };
        sei = next;
    }
    false
}

fn read_extended(data: &[u8]) -> Option<(usize, &[u8])> {
    let mut value = 0usize;
    let mut at = 0;
    loop {
        let byte = *data.get(at)?;
        at += 1;
        value = value.checked_add(usize::from(byte))?;
        if byte != 0xFF {
            return Some((value, data.get(at..)?));
        }
    }
}

fn unescape(data: &[u8]) -> Vec<u8> {
    let mut plain = Vec::with_capacity(data.len());
    let mut zeros = 0usize;
    for &byte in data {
        if zeros >= 2 && byte == 0x03 {
            zeros = 0;
            continue;
        }
        zeros = if byte == 0 {
            zeros.saturating_add(1)
        } else {
            0
        };
        plain.push(byte);
    }
    plain
}
