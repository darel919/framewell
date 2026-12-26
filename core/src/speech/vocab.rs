use super::tokens::EOT;

const BYTE_SLOTS: usize = 324;

pub struct Vocab {
    pieces: Vec<Vec<u8>>,
}

impl Vocab {
    pub fn from_entries<'a>(
        entries: impl IntoIterator<Item = (&'a str, u32)>,
    ) -> Result<Self, String> {
        let table = byte_table();
        let mut pieces = vec![Vec::new(); EOT as usize];
        for (text, id) in entries {
            let Some(slot) = pieces.get_mut(id as usize) else {
                continue;
            };
            *slot = text_bytes(text, &table)?;
        }
        Ok(Self { pieces })
    }

    pub fn decode(&self, tokens: &[u32]) -> String {
        let bytes: Vec<u8> = tokens
            .iter()
            .filter_map(|&token| self.pieces.get(token as usize))
            .flatten()
            .copied()
            .collect();
        String::from_utf8_lossy(&bytes).trim().to_owned()
    }
}

fn text_bytes(text: &str, table: &[Option<u8>; BYTE_SLOTS]) -> Result<Vec<u8>, String> {
    text.chars()
        .map(|symbol| {
            table
                .get(symbol as usize)
                .copied()
                .flatten()
                .ok_or_else(|| format!("vocabulary symbol {symbol:?} is outside the byte alphabet"))
        })
        .collect()
}

fn byte_table() -> [Option<u8>; BYTE_SLOTS] {
    let mut table = [None; BYTE_SLOTS];
    let mut shifted = 256;
    for byte in 0..=255_u8 {
        if is_printable(byte) {
            table[usize::from(byte)] = Some(byte);
        } else {
            table[shifted] = Some(byte);
            shifted += 1;
        }
    }
    table
}

fn is_printable(byte: u8) -> bool {
    matches!(byte, 33..=126 | 161..=172 | 174..=255)
}
