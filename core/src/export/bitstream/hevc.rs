use super::{Header, apply_vui, bits::Bits};

pub fn sps(data: &[u8]) -> Option<Header> {
    let mut bits = Bits::new(data);
    bits.skip(4)?;
    let layers = bits.take(3)? as usize;
    bits.skip(1)?;
    let profile = profile(&mut bits, layers)?;
    bits.ue()?;
    let chroma = bits.ue()?;
    if chroma == 3 {
        bits.skip(1)?;
    }
    bits.many_ue(2)?;
    if bits.flag()? {
        bits.many_ue(4)?;
    }
    let luma = bits.ue()?;
    if chroma > 3 || luma > 8 || bits.ue()? != luma {
        return None;
    }
    let mut header = Header::yuv(profile, chroma, 8 + luma)?;
    let poc = bits.ue()?.checked_add(4)?;
    tools(&mut bits, layers)?;
    references(&mut bits, poc)?;
    bits.skip(2)?;
    if bits.flag()? {
        apply_vui(&mut header, &mut bits)?;
    }
    Some(header)
}

fn profile(bits: &mut Bits<'_>, layers: usize) -> Option<u8> {
    bits.skip(3)?;
    let profile = bits.take(5)? as u8;
    bits.skip(88)?;
    let flags = bits.take(layers * 2)?;
    if layers > 0 {
        bits.skip((8 - layers) * 2)?;
    }
    for index in (0..layers).rev() {
        if flags & (2 << (index * 2)) != 0 {
            bits.skip(88)?;
        }
        if flags & (1 << (index * 2)) != 0 {
            bits.skip(8)?;
        }
    }
    Some(profile)
}

fn tools(bits: &mut Bits<'_>, layers: usize) -> Option<()> {
    let all = bits.flag()?;
    bits.many_ue(if all { (layers as u32 + 1) * 3 } else { 3 })?;
    bits.many_ue(6)?;
    if bits.flag()? && bits.flag()? {
        scaling_lists(bits)?;
    }
    bits.skip(2)?;
    if bits.flag()? {
        bits.skip(8)?;
        bits.many_ue(2)?;
        bits.skip(1)?;
    }
    Some(())
}

fn scaling_lists(bits: &mut Bits<'_>) -> Option<()> {
    for size in 0..4 {
        for _ in 0..if size == 3 { 2 } else { 6 } {
            if !bits.flag()? {
                bits.ue()?;
                continue;
            }
            if size > 1 {
                bits.se()?;
            }
            for _ in 0..((1 << (4 + 2 * size)).min(64)) {
                bits.se()?;
            }
        }
    }
    Some(())
}

fn references(bits: &mut Bits<'_>, poc: u32) -> Option<()> {
    let count = bits.ue()?;
    if count > 64 || poc > 16 {
        return None;
    }
    let mut previous = 0;
    for index in 0..count {
        previous = reference_set(bits, index, previous)?;
    }
    if bits.flag()? {
        let long = bits.ue()?;
        if long > 32 {
            return None;
        }
        bits.skip((long * (poc + 1)) as usize)?;
    }
    Some(())
}

fn reference_set(bits: &mut Bits<'_>, index: u32, previous: u32) -> Option<u32> {
    if index > 0 && bits.flag()? {
        bits.skip(1)?;
        bits.ue()?;
        let mut current = 0;
        for _ in 0..=previous {
            if bits.flag()? || bits.flag()? {
                current += 1;
            }
        }
        return (current <= 64).then_some(current);
    }
    let count = bits.ue()?.checked_add(bits.ue()?)?;
    if count > 64 {
        return None;
    }
    for _ in 0..count {
        bits.ue()?;
        bits.skip(1)?;
    }
    Some(count)
}
