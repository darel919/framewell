const MAX_NAME_UTF16: usize = 200;
const MAX_PART_UTF16: usize = 120;
const DEFAULT_NAME: &str = "Framewell export";
const DEFAULT_TRACK: &str = "Track";
const INVALID_CHARS: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

pub fn gallery_file_name(project_name: &str) -> String {
    format!(
        "{}.mp4",
        safe_part(project_name, DEFAULT_NAME, MAX_NAME_UTF16)
    )
}

pub fn audio_file_name(project_name: &str) -> String {
    format!(
        "{}.m4a",
        safe_part(project_name, DEFAULT_NAME, MAX_NAME_UTF16)
    )
}

pub fn stem_file_name(project_name: &str, track_name: &str) -> String {
    let project = safe_part(project_name, DEFAULT_NAME, MAX_PART_UTF16);
    let track = safe_part(track_name, DEFAULT_TRACK, MAX_PART_UTF16);
    format!("{project} - {track}.m4a")
}

pub fn unique_name(taken: &[String], candidate: &str) -> String {
    let key = |name: &str| name.to_lowercase();
    let is_taken = |name: &str| taken.iter().any(|existing| key(existing) == key(name));
    if !is_taken(candidate) {
        return candidate.to_owned();
    }
    let (stem, extension) = match candidate.rfind('.') {
        Some(dot) => candidate.split_at(dot),
        None => (candidate, ""),
    };
    (2u32..)
        .map(|number| format!("{stem} ({number}){extension}"))
        .find(|name| !is_taken(name))
        .unwrap_or_else(|| candidate.to_owned())
}

fn safe_part(text: &str, fallback: &str, limit: usize) -> String {
    let sanitized: String = text
        .chars()
        .map(|c| {
            if INVALID_CHARS.contains(&c) || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let taken = take_utf16(sanitized.trim(), limit);
    if taken.trim().is_empty() {
        fallback.to_owned()
    } else {
        taken
    }
}

fn take_utf16(text: &str, limit: usize) -> String {
    let mut units = 0;
    text.chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= limit
        })
        .collect()
}
