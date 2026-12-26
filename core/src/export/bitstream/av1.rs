use super::{Header, Observations, Signal, bits::Bits};

pub fn inspect(mut bytes: &[u8], observations: &mut Observations) -> Option<()> {
    while let Some((&header, rest)) = bytes.split_first() {
        if header & 0x83 != 2 {
            return None;
        }
        let mut payload = rest.get(usize::from(header & 4 != 0)..)?;
        let size = leb128(&mut payload)?;
        let obu = payload.get(..size)?;
        match (header >> 3) & 15 {
            1 => observations.header(sequence(obu)?)?,
            5 => {
                let mut payload = obu;
                observations.hdr_metadata |= matches!(leb128(&mut payload)?, 1 | 2 | 4);
            }
            _ => {}
        }
        bytes = payload.get(size..)?;
    }
    Some(())
}

fn leb128(bytes: &mut &[u8]) -> Option<usize> {
    let mut value = 0u64;
    for shift in (0..56).step_by(7) {
        let (&byte, rest) = bytes.split_first()?;
        *bytes = rest;
        value |= u64::from(byte & 127) << shift;
        if byte & 128 == 0 {
            return usize::try_from(value).ok();
        }
    }
    None
}

fn sequence(obu: &[u8]) -> Option<Header> {
    let mut bits = Bits::new(obu);
    let profile = bits.take(3)? as u8;
    bits.skip(1)?;
    let reduced = bits.flag()?;
    if reduced {
        bits.skip(5)?;
    } else {
        operating_points(&mut bits)?;
    }
    let width = bits.take(4)? as usize + 1;
    let height = bits.take(4)? as usize + 1;
    bits.skip(width + height)?;
    if !reduced && bits.flag()? {
        bits.skip(7)?;
    }
    bits.skip(3)?;
    if !reduced {
        inter_tools(&mut bits)?;
    }
    bits.skip(3)?;
    colour_config(&mut bits, profile)
}

fn operating_points(bits: &mut Bits<'_>) -> Option<()> {
    let mut delays = None;
    if bits.flag()? {
        bits.skip(64)?;
        if bits.flag()? {
            bits.ue()?;
        }
        if bits.flag()? {
            delays = Some(bits.take(5)? as usize + 1);
            bits.skip(42)?;
        }
    }
    let display_delay = bits.flag()?;
    let count = bits.take(5)? + 1;
    for _ in 0..count {
        bits.skip(12)?;
        if bits.take(5)? > 7 {
            bits.skip(1)?;
        }
        if let Some(delay) = delays
            && bits.flag()?
        {
            bits.skip(delay * 2 + 1)?;
        }
        if display_delay && bits.flag()? {
            bits.skip(4)?;
        }
    }
    Some(())
}

fn inter_tools(bits: &mut Bits<'_>) -> Option<()> {
    bits.skip(4)?;
    let order_hint = bits.flag()?;
    if order_hint {
        bits.skip(2)?;
    }
    let screen_content = bits.flag()? || bits.flag()?;
    if screen_content && !bits.flag()? {
        bits.skip(1)?;
    }
    if order_hint {
        bits.skip(3)?;
    }
    Some(())
}

fn colour_config(bits: &mut Bits<'_>, profile: u8) -> Option<Header> {
    if profile > 2 {
        return None;
    }
    let high = bits.flag()?;
    let depth = if profile == 2 && high && bits.flag()? {
        12
    } else if high {
        10
    } else {
        8
    };
    let monochrome = profile != 1 && bits.flag()?;
    let mut signal = Signal::default();
    if bits.flag()? {
        signal.primaries = Some(bits.take(8)? as u16);
        signal.transfer = Some(bits.take(8)? as u16);
        signal.matrix = Some(bits.take(8)? as u16);
    }
    let rgb = (signal.primaries, signal.transfer, signal.matrix) == (Some(1), Some(13), Some(0));
    signal.full_range = Some(rgb || bits.flag()?);
    let subsampling = if monochrome {
        0
    } else if rgb || profile == 1 {
        3
    } else if profile == 0 {
        1
    } else if depth != 12 {
        2
    } else if !bits.flag()? {
        3
    } else if bits.flag()? {
        1
    } else {
        2
    };
    Some(Header {
        profile,
        depth,
        subsampling,
        signal,
        chroma_siting: None,
    })
}
