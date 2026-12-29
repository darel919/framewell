use super::cue::{Collector, Reason};
use super::markup::tidy;
use super::time::timestamp;
use super::xml::{Event, Tokens};
use super::{Format, SubtitleError};

pub fn parse(text: &str, collector: &mut Collector) -> Result<(), SubtitleError> {
    let mut walker = Walker::default();
    for event in Tokens::new(text) {
        let event = event.map_err(|error| invalid(error.reason()))?;
        walker.event(event, collector)?;
    }
    walker.finish()
}

fn invalid(reason: &'static str) -> SubtitleError {
    SubtitleError::InvalidDocument {
        format: Format::Ttml,
        reason,
    }
}

#[derive(Default)]
struct Walker {
    root_seen: bool,
    in_body: bool,
    cues_seen: usize,
    cue: Option<OpenCue>,
}

struct OpenCue {
    index: usize,
    span: Result<(i64, i64), Reason>,
    depth: usize,
    text: String,
}

impl Walker {
    fn event(&mut self, event: Event<'_>, collector: &mut Collector) -> Result<(), SubtitleError> {
        match event {
            Event::Open { name, attributes } => self.open(local_name(name), &attributes, collector),
            Event::Close(name) => self.close(local_name(name), collector),
            Event::Text(text) => {
                if let Some(cue) = self.cue.as_mut() {
                    push_collapsed(&mut cue.text, &text);
                }
                Ok(())
            }
        }
    }

    fn open(
        &mut self,
        name: &str,
        attributes: &[(&str, String)],
        collector: &mut Collector,
    ) -> Result<(), SubtitleError> {
        if !self.root_seen {
            if name != "tt" {
                return Err(invalid("root element is not tt"));
            }
            self.root_seen = true;
        }
        report_styling(attributes, collector);
        match name {
            "body" => self.in_body = true,
            "style" => collector.unsupported("TTML style"),
            "region" => collector.unsupported("TTML region"),
            "br" => self.push_break(),
            "p" => self.open_paragraph(attributes),
            _ => {}
        }
        Ok(())
    }

    fn close(&mut self, name: &str, collector: &mut Collector) -> Result<(), SubtitleError> {
        match name {
            "body" => self.in_body = false,
            "p" => return self.close_paragraph(collector),
            _ => {}
        }
        Ok(())
    }

    fn open_paragraph(&mut self, attributes: &[(&str, String)]) {
        if !self.in_body {
            return;
        }
        if let Some(cue) = self.cue.as_mut() {
            cue.depth += 1;
            return;
        }
        self.cues_seen += 1;
        self.cue = Some(OpenCue {
            index: self.cues_seen,
            span: span(attributes),
            depth: 0,
            text: String::new(),
        });
    }

    fn push_break(&mut self) {
        if let Some(cue) = self.cue.as_mut() {
            cue.text.push('\n');
        }
    }

    fn close_paragraph(&mut self, collector: &mut Collector) -> Result<(), SubtitleError> {
        if let Some(cue) = self.cue.as_mut().filter(|cue| cue.depth > 0) {
            cue.depth -= 1;
            return Ok(());
        }
        match self.cue.take() {
            Some(cue) => finish_cue(cue, collector),
            None => Ok(()),
        }
    }

    fn finish(self) -> Result<(), SubtitleError> {
        if self.root_seen {
            Ok(())
        } else {
            Err(invalid("document has no tt root element"))
        }
    }
}

fn finish_cue(cue: OpenCue, collector: &mut Collector) -> Result<(), SubtitleError> {
    match cue.span {
        Ok((start, end)) => collector.cue(cue.index, start, end, tidy(&cue.text)),
        Err(reason) => {
            collector.reject(cue.index, reason);
            Ok(())
        }
    }
}

fn span(attributes: &[(&str, String)]) -> Result<(i64, i64), Reason> {
    let start = attribute(attributes, "begin").map_or(Ok(0), time_value)?;
    match (attribute(attributes, "end"), attribute(attributes, "dur")) {
        (Some(end), _) => Ok((start, time_value(end)?)),
        (None, Some(dur)) => {
            let end = start
                .checked_add(time_value(dur)?)
                .ok_or(Reason::BadTimestamp)?;
            Ok((start, end))
        }
        (None, None) => Err(Reason::UnsupportedTiming),
    }
}

fn time_value(text: &str) -> Result<i64, Reason> {
    timestamp(text).ok_or(Reason::BadTimestamp)
}

fn attribute<'a>(attributes: &'a [(&str, String)], key: &str) -> Option<&'a str> {
    attributes
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value.as_str())
}

fn report_styling(attributes: &[(&str, String)], collector: &mut Collector) {
    for (name, _) in attributes {
        if name.starts_with("tts:") {
            collector.unsupported(format!("TTML {name}"));
        } else if matches!(*name, "style" | "region") {
            collector.unsupported(format!("TTML {name} reference"));
        }
    }
}

fn local_name(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or_default()
}

fn push_collapsed(out: &mut String, text: &str) {
    let mut words = text.split_whitespace();
    let Some(first) = words.next() else {
        if !text.is_empty() {
            separate(out);
        }
        return;
    };
    if text.starts_with(char::is_whitespace) {
        separate(out);
    }
    out.push_str(first);
    for word in words {
        separate(out);
        out.push_str(word);
    }
    if text.ends_with(char::is_whitespace) {
        separate(out);
    }
}

fn separate(out: &mut String) {
    if !out.is_empty() && !out.ends_with(['\n', ' ']) {
        out.push(' ');
    }
}
