pub fn strip_comments(source: &str) -> String {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn matching(text: &str, open: usize) -> usize {
    let mut depth = 0usize;
    let mut quoted = false;
    let mut escaped = false;
    for (index, ch) in text[open..].char_indices() {
        if quoted {
            match (escaped, ch) {
                (true, _) => escaped = false,
                (false, '\\') => escaped = true,
                (false, '"') => quoted = false,
                _ => {}
            }
            continue;
        }
        match ch {
            '"' => quoted = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    return open + index;
                }
            }
            _ => {}
        }
    }
    panic!("unbalanced Rust source")
}

pub fn body_after<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let open = text.find(marker)? + marker.len() - 1;
    Some(&text[open + 1..matching(text, open)])
}

pub fn split_top(text: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut quoted = false;
    let mut start = 0;
    for (index, ch) in text.char_indices() {
        if ch == '"' {
            quoted = !quoted;
        }
        if quoted {
            continue;
        }
        if ch == separator && depth == 0 {
            parts.push(&text[start..index]);
            start = index + ch.len_utf8();
        } else if "([{<".contains(ch) {
            depth += 1;
        } else if ")]}>".contains(ch) {
            depth = depth.saturating_sub(1);
        }
    }
    parts.push(&text[start..]);
    parts
}

pub fn take_attributes(text: &str) -> (Vec<String>, &str) {
    let mut attributes = Vec::new();
    let mut rest = text.trim_start();
    while rest.starts_with("#[") {
        let end = matching(rest, 1);
        attributes.push(rest[2..end].trim().to_owned());
        rest = rest[end + 1..].trim_start();
    }
    (attributes, rest)
}
