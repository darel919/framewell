const MAX_ENTITY_CHARS: usize = 12;

pub fn caption_text(lines: &[&str]) -> String {
    tidy(&strip_tags(&lines.join("\n")))
}

pub fn tidy(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn strip_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        out.push_str(&unescape(&rest[..start]));
        rest = &rest[start..];
        let Some(end) = rest.find('>') else {
            out.push_str(&unescape(rest));
            return out;
        };
        if is_line_break(&rest[1..end]) {
            out.push('\n');
        }
        rest = &rest[end + 1..];
    }
    out.push_str(&unescape(rest));
    out
}

pub fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        match entity(rest) {
            Some((ch, used)) => {
                out.push(ch);
                rest = &rest[used..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn is_line_break(tag: &str) -> bool {
    tag.trim_end_matches('/').trim().eq_ignore_ascii_case("br")
}

fn entity(text: &str) -> Option<(char, usize)> {
    let end = text
        .char_indices()
        .take(MAX_ENTITY_CHARS)
        .find(|(_, ch)| *ch == ';')?
        .0;
    let name = &text[1..end];
    let ch = named(name).or_else(|| numeric(name))?;
    Some((ch, end + 1))
}

fn named(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{a0}'),
        _ => None,
    }
}

fn numeric(name: &str) -> Option<char> {
    let digits = name.strip_prefix('#')?;
    let code = match digits.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None => digits.parse().ok()?,
    };
    char::from_u32(code)
}
