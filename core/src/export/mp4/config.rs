use super::boxes::{be16, tail};
use crate::export::bitstream::{Codec, Observations, Signal};

pub fn parse(codec: Codec, data: &[u8], observations: &mut Observations) -> Option<usize> {
    match codec {
        Codec::Avc => avc(data, observations),
        Codec::Hevc => hevc(data, observations),
        Codec::Av1 => {
            if data.first() != Some(&0x81) {
                return None;
            }
            Codec::obus(tail(data, 4)?, observations)?;
            Some(0)
        }
    }
}

fn avc(data: &[u8], observations: &mut Observations) -> Option<usize> {
    if data.first() != Some(&1) {
        return None;
    }
    let length = usize::from(data.get(4)? & 3) + 1;
    let count = data.get(5)? & 31;
    let mut entries = tail(data, 6)?;
    for _ in 0..count {
        Codec::Avc.nal(take_nal(&mut entries)?, observations)?;
    }
    Some(length)
}

fn hevc(data: &[u8], observations: &mut Observations) -> Option<usize> {
    if data.first() != Some(&1) {
        return None;
    }
    let length = usize::from(data.get(21)? & 3) + 1;
    let arrays = *data.get(22)?;
    let mut entries = tail(data, 23)?;
    for _ in 0..arrays {
        let count = be16(tail(entries, 1)?)?;
        entries = tail(entries, 3)?;
        for _ in 0..count {
            Codec::Hevc.nal(take_nal(&mut entries)?, observations)?;
        }
    }
    Some(length)
}

fn take_nal<'a>(entries: &mut &'a [u8]) -> Option<&'a [u8]> {
    let size = usize::from(be16(entries)?);
    let rest = tail(entries, 2)?;
    let nal = rest.get(..size)?;
    *entries = tail(rest, size)?;
    Some(nal)
}

pub fn sample(
    codec: Codec,
    length: usize,
    mut data: &[u8],
    observations: &mut Observations,
) -> Option<()> {
    if matches!(codec, Codec::Av1) {
        return Codec::obus(data, observations);
    }
    if length == 0 {
        return None;
    }
    while !data.is_empty() {
        let size = data
            .get(..length)?
            .iter()
            .fold(0usize, |size, &byte| (size << 8) | usize::from(byte));
        let payload = tail(data, length)?;
        codec.nal(payload.get(..size)?, observations)?;
        data = tail(payload, size)?;
    }
    Some(())
}

pub enum Colr {
    Signal(Signal),
    Icc,
}

pub fn colour(data: &[u8]) -> Option<Colr> {
    let kind = data.get(..4)?;
    if kind == b"prof" || kind == b"rICC" {
        return Some(Colr::Icc);
    }
    if kind != b"nclx" && kind != b"nclc" {
        return None;
    }
    Some(Colr::Signal(Signal {
        primaries: Some(be16(tail(data, 4)?)?),
        transfer: Some(be16(tail(data, 6)?)?),
        matrix: Some(be16(tail(data, 8)?)?),
        full_range: if kind == b"nclx" {
            Some(data.get(10)? & 0x80 != 0)
        } else {
            None
        },
    }))
}
