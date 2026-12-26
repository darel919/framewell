const MAX_NAME_UTF16: usize = 200;
const DEFAULT_NAME: &str = "Framewell export";
const INVALID_CHARS: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

pub fn gallery_file_name(project_name: &str) -> String {
    let sanitized: String = project_name
        .chars()
        .map(|c| if INVALID_CHARS.contains(&c) { '_' } else { c })
        .collect();
    let taken = take_utf16(sanitized.trim(), MAX_NAME_UTF16);
    let stem = if taken.trim().is_empty() {
        DEFAULT_NAME.to_owned()
    } else {
        taken
    };
    format!("{stem}.mp4")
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
