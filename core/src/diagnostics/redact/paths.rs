use super::run;
use super::{
    ABSOLUTE_PREFIX, ABSOLUTE_TAIL, DOCUMENT_PREFIX, EXTENSION_TAIL, RELATIVE_PATH,
    RELATIVE_PREFIX, STORAGE_PREFIX,
};
use regex_lite::Regex;

const PATH: &str = "<path>";
const PATH_BOUNDARY: &str = ":/.~-";
const DOCUMENT_BOUNDARY: &str = ".-";
const RELATIVE_BOUNDARY: &str = ":/.~-";

pub fn redact_storage(text: &str) -> String {
    replace_candidates(text, &STORAGE_PREFIX, storage_end)
}

pub fn redact_documents(text: &str) -> String {
    replace_candidates(text, &DOCUMENT_PREFIX, document_end)
}

pub fn redact_absolute(text: &str) -> String {
    replace_candidates(text, &ABSOLUTE_PREFIX, absolute_end)
}

pub fn redact_relative(text: &str) -> String {
    replace_candidates(text, &RELATIVE_PREFIX, relative_end)
}

fn replace_candidates(
    text: &str,
    prefix: &Regex,
    extent: fn(&str, usize, usize) -> Option<usize>,
) -> String {
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    let mut search = 0;
    while let Some(found) = prefix.find(&text[search..]) {
        let start = search + found.start();
        match extent(text, start, search + found.end()) {
            Some(end) => {
                out.push_str(&text[copied..start]);
                out.push_str(PATH);
                copied = end;
                search = end;
            }
            None => search = start + 1,
        }
    }
    out.push_str(&text[copied..]);
    out
}

fn storage_end(text: &str, start: usize, body: usize) -> Option<usize> {
    if follows_word_or(text, start, PATH_BOUNDARY) {
        return None;
    }
    Some(extension_or_run(text, body))
}

fn document_end(text: &str, start: usize, body: usize) -> Option<usize> {
    if follows_word_or(text, start, DOCUMENT_BOUNDARY) {
        return None;
    }
    let slashed = text[body..].starts_with('/');
    if slashed && let Some(end) = document_tail(text, body + 1) {
        return Some(end);
    }
    document_tail(text, body)
}

fn document_tail(text: &str, at: usize) -> Option<usize> {
    if let Some(found) = EXTENSION_TAIL.find(&text[at..]) {
        return Some(at + found.end());
    }
    let first = text[at..].chars().next()?;
    if run::is_excluded_start(first) {
        return None;
    }
    let end = run::end(text, at);
    (end > at).then_some(end)
}

fn absolute_end(text: &str, start: usize, body: usize) -> Option<usize> {
    if follows_word_or(text, start, PATH_BOUNDARY) {
        return None;
    }
    ABSOLUTE_TAIL
        .find(&text[body..])
        .map(|found| body + found.end())
}

fn relative_end(text: &str, start: usize, _body: usize) -> Option<usize> {
    if follows_word_or(text, start, RELATIVE_BOUNDARY) {
        return None;
    }
    RELATIVE_PATH
        .find(&text[start..])
        .map(|found| start + found.end())
}

fn extension_or_run(text: &str, body: usize) -> usize {
    EXTENSION_TAIL
        .find(&text[body..])
        .map_or_else(|| run::end(text, body), |found| body + found.end())
}

fn follows_word_or(text: &str, at: usize, extra: &str) -> bool {
    text[..at]
        .chars()
        .next_back()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || extra.contains(c))
}
