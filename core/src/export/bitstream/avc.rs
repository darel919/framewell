use super::{Header, apply_vui, bits::Bits};

pub fn sps(data: &[u8]) -> Option<Header> {
    let mut bits = Bits::new(data);
    let profile = bits.take(8)? as u8;
    bits.skip(16)?;
    bits.ue()?;
    let mut header = if matches!(profile, 66 | 77 | 88) {
        Header::yuv(profile, 1, 8)?
    } else {
        extended(&mut bits, profile)?
    };
    bits.ue()?;
    picture_order(&mut bits)?;
    bits.ue()?;
    bits.skip(1)?;
    bits.many_ue(2)?;
    if !bits.flag()? {
        bits.skip(1)?;
    }
    bits.skip(1)?;
    if bits.flag()? {
        bits.many_ue(4)?;
    }
    if bits.flag()? {
        apply_vui(&mut header, &mut bits)?;
    }
    Some(header)
}

fn extended(bits: &mut Bits<'_>, profile: u8) -> Option<Header> {
    let chroma = bits.ue()?;
    if chroma == 3 {
        bits.skip(1)?;
    }
    let luma = bits.ue()?;
    let chroma_depth = bits.ue()?;
    if chroma > 3 || luma != chroma_depth || luma > 8 {
        return None;
    }
    bits.skip(1)?;
    if bits.flag()? {
        for index in 0..if chroma == 3 { 12 } else { 8 } {
            if bits.flag()? {
                scaling_list(bits, if index < 6 { 16 } else { 64 })?;
            }
        }
    }
    Header::yuv(profile, chroma, 8 + luma)
}

fn scaling_list(bits: &mut Bits<'_>, size: u8) -> Option<()> {
    let (mut last, mut next) = (8, 8);
    for _ in 0..size {
        if next != 0 {
            next = (last + bits.se()?).rem_euclid(256);
        }
        if next != 0 {
            last = next;
        }
    }
    Some(())
}

fn picture_order(bits: &mut Bits<'_>) -> Option<()> {
    match bits.ue()? {
        0 => bits.many_ue(1),
        1 => {
            bits.skip(1)?;
            bits.se()?;
            bits.se()?;
            let count = bits.ue()?;
            if count > 255 {
                return None;
            }
            for _ in 0..count {
                bits.se()?;
            }
            Some(())
        }
        2 => Some(()),
        _ => None,
    }
}
