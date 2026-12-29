const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const PADDING: char = '=';

pub fn encode(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = (u32::from(chunk[0]) << 16)
            | (u32::from(chunk.get(1).copied().unwrap_or(0)) << 8)
            | u32::from(chunk.get(2).copied().unwrap_or(0));
        let significant = chunk.len() + 1;
        for sextet in 0..4 {
            if sextet < significant {
                let index = (group >> (18 - 6 * sextet)) & 0x3F;
                text.push(char::from(ALPHABET[index as usize]));
            } else {
                text.push(PADDING);
            }
        }
    }
    text
}

pub fn decode(text: &str) -> Result<Vec<u8>, String> {
    let digits = text.trim_end_matches(PADDING);
    if !text.len().is_multiple_of(4) || text.len() - digits.len() > 2 {
        return Err("base64 length is not a multiple of four".into());
    }
    let mut bytes = Vec::with_capacity(digits.len() * 3 / 4);
    let mut group = 0_u32;
    let mut bits = 0_u32;
    for character in digits.bytes() {
        let value = ALPHABET
            .iter()
            .position(|&symbol| symbol == character)
            .ok_or("base64 contains a character outside the alphabet")?;
        group = (group << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((group >> bits) as u8);
            group &= (1 << bits) - 1;
        }
    }
    Ok(bytes)
}
