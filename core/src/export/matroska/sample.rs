use super::ebml::data_vint;
use super::mp4::config;
use crate::export::bitstream::{Codec, Observations};

pub(super) fn frames_in_block(bytes: &[u8]) -> Option<(u64, Vec<&[u8]>)> {
    let (number, number_len) = data_vint(bytes)?;
    if number == 0 {
        return None;
    }
    let flags_at = number_len.checked_add(2)?;
    let flags = *bytes.get(flags_at)?;
    let data_at = flags_at.checked_add(1)?;
    let data = bytes.get(data_at..)?;
    let lacing = (flags >> 1) & 3;
    let samples = match lacing {
        0 => vec![data],
        1 => xiph_frames(data)?,
        2 => fixed_frames(data)?,
        3 => ebml_frames(data)?,
        _ => return None,
    };
    Some((number, samples))
}

fn xiph_frames(data: &[u8]) -> Option<Vec<&[u8]>> {
    let count = usize::from(*data.first()?).checked_add(1)?;
    if count < 2 {
        return None;
    }
    let mut at = 1;
    let mut sizes = Vec::with_capacity(count);
    for _ in 1..count {
        let mut size = 0usize;
        loop {
            let byte = usize::from(*data.get(at)?);
            at += 1;
            size = size.checked_add(byte)?;
            if byte < 255 {
                break;
            }
        }
        sizes.push(size);
    }
    split_frames(data.get(at..)?, sizes)
}

fn fixed_frames(data: &[u8]) -> Option<Vec<&[u8]>> {
    let count = usize::from(*data.first()?).checked_add(1)?;
    if count < 2 {
        return None;
    }
    let payload = data.get(1..)?;
    if payload.is_empty() || payload.len() % count != 0 {
        return None;
    }
    Some(payload.chunks_exact(payload.len() / count).collect())
}

fn ebml_frames(data: &[u8]) -> Option<Vec<&[u8]>> {
    let count = usize::from(*data.first()?).checked_add(1)?;
    if count < 2 {
        return None;
    }
    let mut at = 1;
    let (first, width) = data_vint(data.get(at..)?)?;
    at = at.checked_add(width)?;
    let mut sizes = vec![usize::try_from(first).ok()?];
    for _ in 2..count {
        let (encoded, width) = data_vint(data.get(at..)?)?;
        at = at.checked_add(width)?;
        let bias = (1i64 << (7 * width - 1)) - 1;
        let previous = i64::try_from(*sizes.last()?).ok()?;
        let current = previous.checked_add(i64::try_from(encoded).ok()?.checked_sub(bias)?)?;
        sizes.push(usize::try_from(current).ok()?);
    }
    split_frames(data.get(at..)?, sizes)
}

fn split_frames(mut data: &[u8], mut sizes: Vec<usize>) -> Option<Vec<&[u8]>> {
    let specified = sizes
        .iter()
        .try_fold(0usize, |sum, size| sum.checked_add(*size))?;
    let last = data.len().checked_sub(specified)?;
    if last == 0 {
        return None;
    }
    sizes.push(last);
    let mut frames = Vec::with_capacity(sizes.len());
    for size in sizes {
        if size == 0 {
            return None;
        }
        frames.push(data.get(..size)?);
        data = data.get(size..)?;
    }
    data.is_empty().then_some(frames)
}

pub(super) fn inspect_sample(
    codec: Codec,
    length: Option<usize>,
    sample: &[u8],
    observations: &mut Observations,
) -> Option<()> {
    match codec {
        Codec::Av1 => config::sample(codec, 0, sample, observations),
        Codec::Avc if length.is_none() => annex_b(sample, observations),
        Codec::Avc | Codec::Hevc => config::sample(codec, length?, sample, observations),
    }
}

fn annex_b(data: &[u8], observations: &mut Observations) -> Option<()> {
    let (first, mut next) = start_code(data, 0)?;
    if data.get(..first)?.iter().any(|byte| *byte != 0) {
        return None;
    }
    let mut found = false;
    loop {
        let mut end = start_code(data, next).map_or(data.len(), |(start, _)| start);
        while end > next && data.get(end - 1) == Some(&0) {
            end -= 1;
        }
        let nal = data.get(next..end)?;
        if nal.is_empty() {
            return None;
        }
        Codec::Avc.nal(nal, observations)?;
        found = true;
        let Some((start, after)) = start_code(data, end) else {
            break;
        };
        next = after;
        if start != end {
            return None;
        }
    }
    found.then_some(())
}

fn start_code(data: &[u8], from: usize) -> Option<(usize, usize)> {
    let mut at = from;
    while at.checked_add(3)? <= data.len() {
        if data.get(at..at + 3) == Some(&[0, 0, 1]) {
            return Some((at, at + 3));
        }
        if data.get(at..at + 4) == Some(&[0, 0, 0, 1]) {
            return Some((at, at + 4));
        }
        at += 1;
    }
    None
}
