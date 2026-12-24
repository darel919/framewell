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
