mod paths;
mod run;

use regex_lite::Regex;
use std::sync::LazyLock;

const WORDS: &str = r#"[^\s/'"<>]+(?: [^\s/'"<>]+)*"#;

static CONTENT_URI: LazyLock<Regex> = LazyLock::new(|| compile(r#"content://[^\s'"<>]+"#));
static FILE_URI: LazyLock<Regex> = LazyLock::new(|| compile(r#"file://[^\s'"<>]+"#));
static WEB_TOKEN: LazyLock<Regex> = LazyLock::new(|| compile(r"\beyJ[\w-]+\.[\w-]+\.[\w-]+"));
static BEARER: LazyLock<Regex> = LazyLock::new(|| compile(r"(?i)bearer\s+[\w.~+/=-]+"));
static QUOTED: LazyLock<Regex> = LazyLock::new(|| compile(r#""[^"\n]+""#));
static CREDENTIAL: LazyLock<Regex> = LazyLock::new(|| {
    compile(
        r#"(?i)(token|secret|password|passwd|authorization|api[_-]?key)("?\s*[:=]\s*"?)[^\s"',;&]+"#,
    )
});

static STORAGE_PREFIX: LazyLock<Regex> = LazyLock::new(|| compile(r"/(?:storage|sdcard|data)/"));
static DOCUMENT_PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    compile(r"(?:primary|home|downloads|emulated|raw|[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}):")
});
static ABSOLUTE_PREFIX: LazyLock<Regex> = LazyLock::new(|| compile("/"));
static EXTENSION_TAIL: LazyLock<Regex> =
    LazyLock::new(|| compile(&format!(r"^(?:(?:{WORDS}/)*{WORDS}\.\w{{1,5}}\b)")));
static ABSOLUTE_TAIL: LazyLock<Regex> = LazyLock::new(|| {
    compile(&format!(
        r#"^(?:(?:{WORDS}/)*(?:{WORDS}\.\w{{1,5}}\b|[^\s/'"<>]+))"#
    ))
});

static RELATIVE_PREFIX: LazyLock<Regex> = LazyLock::new(|| compile(r"[\w.~-]+/"));
static RELATIVE_PATH: LazyLock<Regex> =
    LazyLock::new(|| compile(r"^(?:[\w.~-]+/)+[\w.~-]+\.\w{1,5}\b"));

pub fn redact_report(text: &str) -> String {
    paths::redact_relative(&redact(text))
}

pub fn redact(text: &str) -> String {
    let text = replace_all(text, &CONTENT_URI, "<content-uri>");
    let text = replace_all(&text, &FILE_URI, "<file-uri>");
    let text = paths::redact_storage(&text);
    let text = paths::redact_documents(&text);
    let text = paths::redact_absolute(&text);
    let text = replace_all(&text, &WEB_TOKEN, "<token>");
    let text = replace_all(&text, &BEARER, "Bearer <redacted>");
    let text = replace_all(&text, &QUOTED, "\"<text>\"");
    replace_all(&text, &CREDENTIAL, "${1}${2}<redacted>")
}

fn compile(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the redaction pattern is a valid constant")
}

fn replace_all(text: &str, pattern: &Regex, replacement: &str) -> String {
    pattern.replace_all(text, replacement).into_owned()
}
