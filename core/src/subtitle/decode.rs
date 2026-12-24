use super::SubtitleError;

const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];
const UTF16_LE_BOM: &[u8] = &[0xFF, 0xFE];
const UTF16_BE_BOM: &[u8] = &[0xFE, 0xFF];

pub fn decode(bytes: &[u8]) -> Result<String, SubtitleError> {
    let text = if let Some(rest) = bytes.strip_prefix(UTF8_BOM) {
        utf8(rest)?
    } else if let Some(rest) = bytes.strip_prefix(UTF16_LE_BOM) {
        utf16(rest, u16::from_le_bytes)?
    } else if let Some(rest) = bytes.strip_prefix(UTF16_BE_BOM) {
        utf16(rest, u16::from_be_bytes)?
    } else {
        utf8(bytes)?
    };
    if text.contains('\0') {
        return Err(SubtitleError::Undecodable(
            "text contains NUL bytes, UTF-16 without a byte order mark is not supported",
        ));
    }
    Ok(normalize_newlines(text))
}

fn utf8(bytes: &[u8]) -> Result<String, SubtitleError> {
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|_| SubtitleError::Undecodable("input is not valid UTF-8"))
}

fn utf16(bytes: &[u8], to_unit: fn([u8; 2]) -> u16) -> Result<String, SubtitleError> {
    let (pairs, remainder) = bytes.as_chunks::<2>();
    if !remainder.is_empty() {
        return Err(SubtitleError::Undecodable(
            "UTF-16 input has an odd number of bytes",
        ));
    }
    let units = pairs.iter().map(|pair| to_unit(*pair));
    char::decode_utf16(units)
        .collect::<Result<String, _>>()
        .map_err(|_| SubtitleError::Undecodable("UTF-16 input has an unpaired surrogate"))
}

fn normalize_newlines(text: String) -> String {
    if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text
    }
}
