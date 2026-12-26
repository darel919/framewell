pub fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r')
}

pub fn is_excluded_start(c: char) -> bool {
    is_space(c) || matches!(c, '\'' | '"' | '<' | '>' | '(' | ')' | ',' | ';')
}

pub fn end(text: &str, from: usize) -> usize {
    let mut chars = text[from..].chars().peekable();
    let mut end = from;
    while let Some(current) = chars.next() {
        if !takes(current, chars.peek().copied()) {
            break;
        }
        end += current.len_utf8();
    }
    end
}

fn takes(current: char, next: Option<char>) -> bool {
    match current {
        '.' => next.is_some_and(|c| !is_space(c)),
        ' ' => next.is_some_and(is_clause_char),
        _ => is_clause_char(current),
    }
}

fn is_clause_char(c: char) -> bool {
    !is_space(c) && !matches!(c, '\'' | '"' | '<' | '>' | '(' | ')' | ',' | ';' | '.')
}
