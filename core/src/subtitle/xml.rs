use super::markup::unescape;

type Attribute<'a> = (&'a str, String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XmlError {
    Unterminated,
    Malformed,
    Mismatched,
}

impl XmlError {
    pub fn reason(self) -> &'static str {
        match self {
            Self::Unterminated => "markup is not terminated",
            Self::Malformed => "markup is malformed",
            Self::Mismatched => "element nesting is mismatched",
        }
    }
}

pub enum Event<'a> {
    Open {
        name: &'a str,
        attributes: Vec<Attribute<'a>>,
    },
    Close(&'a str),
    Text(String),
}

pub struct Tokens<'a> {
    rest: &'a str,
    stack: Vec<&'a str>,
    pending_close: Option<&'a str>,
}

impl<'a> Tokens<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            rest: text,
            stack: Vec::new(),
            pending_close: None,
        }
    }

    fn markup(&mut self) -> Result<Option<Event<'a>>, XmlError> {
        let rest = self.rest;
        if let Some(body) = rest.strip_prefix("<!--") {
            return self.skip_past(body, "-->");
        }
        if let Some(body) = rest.strip_prefix("<![CDATA[") {
            return self.cdata(body);
        }
        if let Some(body) = rest.strip_prefix("<?").or_else(|| rest.strip_prefix("<!")) {
            return self.skip_past(body, ">");
        }
        if let Some(body) = rest.strip_prefix("</") {
            return self.close_tag(body);
        }
        self.open_tag(rest)
    }

    fn skip_past(
        &mut self,
        body: &'a str,
        terminator: &str,
    ) -> Result<Option<Event<'a>>, XmlError> {
        let end = body.find(terminator).ok_or(XmlError::Unterminated)?;
        self.rest = &body[end + terminator.len()..];
        Ok(None)
    }

    fn cdata(&mut self, body: &'a str) -> Result<Option<Event<'a>>, XmlError> {
        let end = body.find("]]>").ok_or(XmlError::Unterminated)?;
        self.rest = &body[end + "]]>".len()..];
        Ok(Some(Event::Text(body[..end].to_owned())))
    }

    fn close_tag(&mut self, body: &'a str) -> Result<Option<Event<'a>>, XmlError> {
        let end = body.find('>').ok_or(XmlError::Unterminated)?;
        let name = body[..end].trim();
        self.rest = &body[end + 1..];
        match self.stack.pop() {
            Some(open) if open == name => Ok(Some(Event::Close(name))),
            _ => Err(XmlError::Mismatched),
        }
    }

    fn open_tag(&mut self, rest: &'a str) -> Result<Option<Event<'a>>, XmlError> {
        let body = &rest[1..];
        let name_end = body
            .find(|ch: char| ch.is_whitespace() || ch == '/' || ch == '>')
            .unwrap_or(body.len());
        let name = &body[..name_end];
        if name.is_empty() || name.contains('<') {
            return Err(XmlError::Malformed);
        }
        let (attributes, after, empty) = attributes(&body[name_end..])?;
        self.rest = after;
        if empty {
            self.pending_close = Some(name);
        } else {
            self.stack.push(name);
        }
        Ok(Some(Event::Open { name, attributes }))
    }

    fn text(&mut self) -> Event<'a> {
        let rest = self.rest;
        let end = rest.find('<').unwrap_or(rest.len());
        self.rest = &rest[end..];
        Event::Text(unescape(&rest[..end]))
    }

    fn end(&mut self) -> Option<Result<Event<'a>, XmlError>> {
        if self.stack.is_empty() {
            None
        } else {
            self.abort();
            Some(Err(XmlError::Unterminated))
        }
    }

    fn abort(&mut self) {
        self.rest = "";
        self.stack.clear();
        self.pending_close = None;
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Result<Event<'a>, XmlError>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(name) = self.pending_close.take() {
            return Some(Ok(Event::Close(name)));
        }
        loop {
            if self.rest.is_empty() {
                return self.end();
            }
            let step = if self.rest.starts_with('<') {
                self.markup()
            } else {
                Ok(Some(self.text()))
            };
            match step {
                Ok(Some(event)) => return Some(Ok(event)),
                Ok(None) => {}
                Err(error) => {
                    self.abort();
                    return Some(Err(error));
                }
            }
        }
    }
}

fn attributes(mut cursor: &str) -> Result<(Vec<Attribute<'_>>, &str, bool), XmlError> {
    let mut attributes = Vec::new();
    loop {
        cursor = cursor.trim_start();
        if let Some(after) = cursor.strip_prefix("/>") {
            return Ok((attributes, after, true));
        }
        if let Some(after) = cursor.strip_prefix('>') {
            return Ok((attributes, after, false));
        }
        let (attribute, after) = attribute(cursor)?;
        attributes.push(attribute);
        cursor = after;
    }
}

fn attribute(cursor: &str) -> Result<(Attribute<'_>, &str), XmlError> {
    let equals = cursor.find('=').ok_or(XmlError::Malformed)?;
    let name = cursor[..equals].trim_end();
    let value = cursor[equals + 1..].trim_start();
    let quote = value
        .chars()
        .next()
        .filter(|&ch| matches!(ch, '"' | '\''))
        .ok_or(XmlError::Malformed)?;
    let body = &value[1..];
    let close = body.find(quote).ok_or(XmlError::Unterminated)?;
    if !is_attribute_name(name) {
        return Err(XmlError::Malformed);
    }
    Ok(((name, unescape(&body[..close])), &body[close + 1..]))
}

fn is_attribute_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(|ch: char| ch.is_whitespace() || matches!(ch, '<' | '>' | '"' | '\''))
}
