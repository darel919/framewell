pub const EOT: u32 = 50257;
pub const SOT: u32 = 50258;
pub const LANGUAGE_FIRST: u32 = 50259;
pub const TRANSCRIBE: u32 = 50359;
pub const NO_TIMESTAMPS: u32 = 50363;
pub const TIMESTAMP_BEGIN: u32 = 50364;
pub const TIMESTAMP_END: u32 = 51864;
pub const VOCAB_SIZE: usize = 51865;
pub const PROMPT_LEN: usize = 3;
pub const TIMESTAMP_STEP_US: i64 = 20_000;

pub const LANGUAGES: [&str; 99] = [
    "en", "zh", "de", "es", "ru", "ko", "fr", "ja", "pt", "tr", "pl", "ca", "nl", "ar", "sv", "it",
    "id", "hi", "fi", "vi", "he", "uk", "el", "ms", "cs", "ro", "da", "hu", "ta", "no", "th", "ur",
    "hr", "bg", "lt", "la", "mi", "ml", "cy", "sk", "te", "fa", "lv", "bn", "sr", "az", "sl", "kn",
    "et", "mk", "br", "eu", "is", "hy", "ne", "mn", "bs", "kk", "sq", "sw", "gl", "mr", "pa", "si",
    "km", "sn", "yo", "so", "af", "oc", "ka", "be", "tg", "sd", "gu", "am", "yi", "lo", "uz", "fo",
    "ht", "ps", "tk", "nn", "mt", "sa", "lb", "my", "bo", "tl", "mg", "as", "tt", "haw", "ln",
    "ha", "ba", "jw", "su",
];

pub const LANGUAGE_LAST: u32 = LANGUAGE_FIRST + LANGUAGES.len() as u32 - 1;

pub fn is_timestamp(token: u32) -> bool {
    (TIMESTAMP_BEGIN..=TIMESTAMP_END).contains(&token)
}

pub fn timestamp_us(token: u32) -> i64 {
    i64::from(token - TIMESTAMP_BEGIN) * TIMESTAMP_STEP_US
}

pub fn language_code(index: usize) -> Option<&'static str> {
    LANGUAGES.get(index).copied()
}
