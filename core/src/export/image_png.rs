use crate::compositor::Frame;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Depth {
    Eight,
    Sixteen,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Signal {
    Rec709,
    Rec2100Pq,
    Rec2100Hlg,
}

impl Signal {
    fn cicp(self) -> [u8; 4] {
        match self {
            Self::Rec709 => [1, 1, 0, 1],
            Self::Rec2100Pq => [9, 16, 0, 1],
            Self::Rec2100Hlg => [9, 18, 0, 1],
        }
    }
}

pub fn encode(frame: &Frame, depth: Depth, signal: Signal) -> Result<Vec<u8>, String> {
    let width = u32::try_from(frame.width()).map_err(|_| "PNG width is too large")?;
    let height = u32::try_from(frame.height()).map_err(|_| "PNG height is too large")?;
    if width == 0 || height == 0 || width > i32::MAX as u32 || height > i32::MAX as u32 {
        return Err("Invalid PNG dimensions".into());
    }
    let bytes_per_sample = match depth {
        Depth::Eight => 1,
        Depth::Sixteen => 2,
    };
    let row = frame
        .width()
        .checked_mul(3)
        .and_then(|n| n.checked_mul(bytes_per_sample))
        .and_then(|n| n.checked_add(1))
        .ok_or("PNG dimensions overflow")?;
    let raw_len = row
        .checked_mul(frame.height())
        .ok_or("PNG dimensions overflow")?;
    let mut raw = Vec::new();
    raw.try_reserve_exact(raw_len)
        .map_err(|_| "Insufficient memory for PNG")?;
    for y in 0..frame.height() {
        raw.push(0);
        for x in 0..frame.width() {
            let pixel = frame.pixel(x, y);
            if !pixel[3].is_finite() || (pixel[3] - 1.0).abs() > f32::EPSILON {
                return Err("PNG input must be flattened onto black".into());
            }
            for value in pixel.into_iter().take(3) {
                if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                    return Err("PNG input contains an out-of-range colour value".into());
                }
                match depth {
                    Depth::Eight => raw.push((value * 255.0).round() as u8),
                    Depth::Sixteen => {
                        raw.extend_from_slice(&((value * 65535.0).round() as u16).to_be_bytes())
                    }
                }
            }
        }
    }
    let compressed = zlib_stored(&raw)?;
    let mut result = Vec::new();
    result
        .try_reserve(
            compressed
                .len()
                .checked_add(100)
                .ok_or("PNG size overflow")?,
        )
        .map_err(|_| "Insufficient memory for PNG")?;
    result.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[
        match depth {
            Depth::Eight => 8,
            Depth::Sixteen => 16,
        },
        2,
        0,
        0,
        0,
    ]);
    chunk(&mut result, b"IHDR", &header)?;
    chunk(&mut result, b"cICP", &signal.cicp())?;
    chunk(&mut result, b"IDAT", &compressed)?;
    chunk(&mut result, b"IEND", &[])?;
    Ok(result)
}

fn chunk(output: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) -> Result<(), String> {
    let length = u32::try_from(data.len()).map_err(|_| "PNG chunk is too large")?;
    if length > i32::MAX as u32 {
        return Err("PNG chunk is too large".into());
    }
    output.extend_from_slice(&length.to_be_bytes());
    output.extend_from_slice(kind);
    output.extend_from_slice(data);
    let mut crc = crc32fast::Hasher::new();
    crc.update(kind);
    crc.update(data);
    output.extend_from_slice(&crc.finalize().to_be_bytes());
    Ok(())
}

fn zlib_stored(raw: &[u8]) -> Result<Vec<u8>, String> {
    let blocks = raw.len().div_ceil(65535).max(1);
    let capacity = raw
        .len()
        .checked_add(blocks.checked_mul(5).ok_or("PNG size overflow")?)
        .and_then(|n| n.checked_add(6))
        .ok_or("PNG size overflow")?;
    let mut data = Vec::new();
    data.try_reserve_exact(capacity)
        .map_err(|_| "Insufficient memory for PNG")?;
    data.extend_from_slice(&[0x78, 0x01]);
    if raw.is_empty() {
        data.extend_from_slice(&[1, 0, 0, 255, 255]);
    }
    for (index, block) in raw.chunks(65535).enumerate() {
        data.push(u8::from(index + 1 == blocks));
        let len = u16::try_from(block.len()).map_err(|_| "PNG block is too large")?;
        data.extend_from_slice(&len.to_le_bytes());
        data.extend_from_slice(&(!len).to_le_bytes());
        data.extend_from_slice(block);
    }
    let (mut a, mut b) = (1_u32, 0_u32);
    for &byte in raw {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    data.extend_from_slice(&((b << 16) | a).to_be_bytes());
    Ok(data)
}

#[cfg(any(target_os = "android", test))]
pub(super) fn verify(mut input: impl std::io::Read) -> Result<(), String> {
    fn read(input: &mut impl std::io::Read, target: &mut [u8]) -> Result<(), String> {
        input
            .read_exact(target)
            .map_err(|error| format!("PNG readback: {error}"))
    }

    let mut signature = [0; 8];
    read(&mut input, &mut signature)?;
    if &signature != b"\x89PNG\r\n\x1a\n" {
        return Err("PNG readback has an invalid signature.".into());
    }
    let mut buffer = [0; 16 * 1024];
    for (kind, size) in [
        (b"IHDR", Some(13)),
        (b"cICP", Some(4)),
        (b"IDAT", None),
        (b"IEND", Some(0)),
    ] {
        let mut length = [0; 4];
        let mut observed_kind = [0; 4];
        read(&mut input, &mut length)?;
        read(&mut input, &mut observed_kind)?;
        let length = u32::from_be_bytes(length);
        if &observed_kind != kind
            || size.is_some_and(|size| size != length)
            || length > i32::MAX as u32
        {
            return Err("PNG readback has an unexpected chunk.".into());
        }
        let mut crc = crc32fast::Hasher::new();
        crc.update(kind);
        let mut remaining = length as usize;
        while remaining > 0 {
            let count = remaining.min(buffer.len());
            let bytes = &mut buffer[..count];
            read(&mut input, bytes)?;
            crc.update(bytes);
            remaining -= count;
        }
        let mut expected = [0; 4];
        read(&mut input, &mut expected)?;
        if crc.finalize() != u32::from_be_bytes(expected) {
            return Err("PNG readback has a mismatched chunk CRC.".into());
        }
    }
    if input
        .read(&mut signature)
        .map_err(|error| error.to_string())?
        != 0
    {
        return Err("PNG readback has trailing bytes.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Depth, Signal, encode, verify};
    use crate::compositor::Frame;

    #[test]
    fn writes_16_bit_rgb_and_pq_tag() {
        let frame = Frame::from_fn(1, 1, |_, _| [0.0, 0.5, 1.0, 1.0]);
        let png = encode(&frame, Depth::Sixteen, Signal::Rec2100Pq).expect("encode");
        verify(png.as_slice()).expect("PNG readback");
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&png[24..29], &[16, 2, 0, 0, 0]);
        assert_eq!(&png[37..41], b"cICP");
        assert_eq!(&png[41..45], &[9, 16, 0, 1]);
        assert!(
            png.windows(7)
                .any(|bytes| bytes == [0, 0, 0, 128, 0, 255, 255])
        );
    }

    #[test]
    fn rejects_unrepresentable_values() {
        let frame = Frame::from_fn(1, 1, |_, _| [f32::NAN, 0.0, 0.0, 1.0]);
        assert!(encode(&frame, Depth::Eight, Signal::Rec709).is_err());
    }
}
