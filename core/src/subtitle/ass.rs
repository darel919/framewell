use super::cue::{Collector, Reason};
use super::markup::tidy;
use super::time::clock;
use super::{Format, SubtitleError};

pub fn parse(text: &str, collector: &mut Collector) -> Result<(), SubtitleError> {
    let mut parser = Parser::default();
    for line in text.lines().map(str::trim) {
        parser.line(line, collector)?;
    }
    Ok(())
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Section {
    #[default]
    Other,
    Styles,
    Events,
}

impl Section {
    fn named(header: &str) -> Self {
        match header.trim().to_ascii_lowercase().as_str() {
            "events" => Self::Events,
            "v4+ styles" | "v4 styles" | "v4 styles+" => Self::Styles,
            _ => Self::Other,
        }
    }
}

#[derive(Clone, Copy)]
struct Columns {
    start: usize,
    end: usize,
    count: usize,
}

impl Default for Columns {
    fn default() -> Self {
        Self {
            start: 1,
            end: 2,
            count: 10,
        }
    }
}

impl Columns {
    fn from_format(body: &str) -> Result<Self, SubtitleError> {
        let names: Vec<String> = body
            .split(',')
            .map(|name| name.trim().to_ascii_lowercase())
            .collect();
        let position = |wanted: &str| names.iter().position(|name| name == wanted);
        match (position("start"), position("end"), names.last()) {
            (Some(start), Some(end), Some(last)) if last == "text" => Ok(Self {
                start,
                end,
                count: names.len(),
            }),
            _ => Err(SubtitleError::InvalidDocument {
                format: Format::AssSsa,
                reason: "Events Format line needs Start, End and a final Text column",
            }),
        }
    }
}

#[derive(Default)]
struct Parser {
    section: Section,
    columns: Columns,
    events: usize,
}

impl Parser {
    fn line(&mut self, line: &str, collector: &mut Collector) -> Result<(), SubtitleError> {
        if let Some(header) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            self.section = Section::named(header);
            return Ok(());
        }
        let Some((key, body)) = line.split_once(':') else {
            return Ok(());
        };
        match (self.section, key.trim()) {
            (Section::Events, "Format") => self.columns = Columns::from_format(body)?,
            (Section::Events, "Dialogue") => self.event(body, collector)?,
            (Section::Styles, "Style") => {
                collector.unsupported(format!("ASS style {}", style_name(body)));
            }
            _ => {}
        }
        Ok(())
    }

    fn event(&mut self, body: &str, collector: &mut Collector) -> Result<(), SubtitleError> {
        self.events += 1;
        let index = self.events;
        let columns = self.columns;
        let fields: Vec<&str> = body.splitn(columns.count, ',').collect();
        if fields.len() != columns.count {
            collector.reject(index, Reason::BadEvent);
            return Ok(());
        }
        let (Some(start), Some(end)) = (
            clock(fields[columns.start].trim()),
            clock(fields[columns.end].trim()),
        ) else {
            collector.reject(index, Reason::BadTimestamp);
            return Ok(());
        };
        let text = event_text(fields[columns.count - 1], collector);
        collector.cue(index, start, end, text)
    }
}

fn style_name(body: &str) -> &str {
    body.split(',').next().unwrap_or_default().trim()
}

fn event_text(raw: &str, collector: &mut Collector) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(open) = rest.find('{') {
        let Some(len) = rest[open..].find('}') else {
            break;
        };
        out.push_str(&rest[..open]);
        record_overrides(&rest[open + 1..open + len], collector);
        rest = &rest[open + len + 1..];
    }
    out.push_str(rest);
    tidy(
        &out.replace("\\N", "\n")
            .replace("\\n", " ")
            .replace("\\h", " "),
    )
}

fn record_overrides(block: &str, collector: &mut Collector) {
    for segment in block.split('\\').skip(1) {
        let name: String = segment
            .trim_start_matches(|ch: char| ch.is_ascii_digit())
            .chars()
            .take_while(char::is_ascii_alphabetic)
            .collect();
        if !name.is_empty() {
            collector.unsupported(format!("ASS override \\{name}"));
        }
    }
}
