use super::source::{body_after, split_top, strip_comments, take_attributes};

const SERDE_KEYS: [&str; 9] = [
    "default",
    "deny_unknown_fields",
    "rename_all",
    "rename_all_fields",
    "rename",
    "tag",
    "skip_serializing_if",
    "deserialize_with",
    "try_from",
];

pub struct Field {
    pub name: String,
    pub ty: String,
    pub attributes: Vec<String>,
}

pub struct Variant {
    pub name: String,
    pub attributes: Vec<String>,
    pub fields: Vec<Field>,
}

pub enum Shape {
    Struct(Vec<Field>),
    Enum(Vec<Variant>),
}

pub struct Item {
    pub name: String,
    pub attributes: Vec<String>,
    pub shape: Shape,
    pub defaults: Vec<(String, String)>,
}

impl Variant {
    pub fn is_default(&self) -> bool {
        self.attributes
            .iter()
            .any(|attribute| attribute == "default")
    }
}

impl Item {
    pub fn tag(&self) -> Option<String> {
        serde_value(&self.attributes, "tag")
    }

    pub fn field_rule(&self) -> Option<String> {
        let key = match self.shape {
            Shape::Struct(_) => "rename_all",
            Shape::Enum(_) => "rename_all_fields",
        };
        serde_value(&self.attributes, key)
    }

    pub fn variant_wire(&self, variant: &Variant) -> String {
        let rule = serde_value(&self.attributes, "rename_all");
        wire_name(&variant.name, &variant.attributes, rule.as_deref())
    }
}

pub fn lower_first(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

pub fn camel(name: &str) -> String {
    let mut parts = name.split('_');
    let mut output = lower_first(parts.next().unwrap_or_default());
    for part in parts {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            output.extend(first.to_uppercase());
            output.push_str(chars.as_str());
        }
    }
    output
}

fn serde_entries(attributes: &[String]) -> Vec<(String, Option<String>)> {
    let mut entries = Vec::new();
    for attribute in attributes {
        let Some(arguments) = attribute
            .strip_prefix("serde(")
            .and_then(|rest| rest.strip_suffix(')'))
        else {
            continue;
        };
        for argument in split_top(arguments, ',') {
            let argument = argument.trim();
            if argument.is_empty() {
                continue;
            }
            let (key, value) = match argument.split_once('=') {
                Some((key, value)) => (key.trim(), Some(value.trim().trim_matches('"').to_owned())),
                None => (argument, None),
            };
            assert!(
                SERDE_KEYS.contains(&key),
                "unsupported serde attribute: {key}"
            );
            entries.push((key.to_owned(), value));
        }
    }
    entries
}

pub fn serde_value(attributes: &[String], key: &str) -> Option<String> {
    serde_entries(attributes)
        .into_iter()
        .find_map(|(name, value)| if name == key { value } else { None })
}

pub fn serde_flag(attributes: &[String], key: &str) -> bool {
    serde_entries(attributes)
        .iter()
        .any(|(name, _)| name == key)
}

pub fn wire_name(name: &str, attributes: &[String], rule: Option<&str>) -> String {
    if let Some(renamed) = serde_value(attributes, "rename") {
        return renamed;
    }
    match rule {
        None => name.to_owned(),
        Some("camelCase") => camel(name),
        Some(other) => panic!("unsupported serde rename rule: {other}"),
    }
}

pub fn declared(source: &str) -> Vec<String> {
    strip_comments(source)
        .lines()
        .filter_map(|line| {
            let rest = line
                .strip_prefix("pub struct ")
                .or_else(|| line.strip_prefix("pub enum "))?;
            rest.trim_end().strip_suffix(" {").map(str::to_owned)
        })
        .collect()
}

pub fn item(source: &str, name: &str) -> Item {
    let source = strip_comments(source);
    for keyword in ["struct", "enum"] {
        let declaration = format!("pub {keyword} {name} {{");
        let Some(body) = body_after(&source, &declaration) else {
            continue;
        };
        let shape = if keyword == "struct" {
            Shape::Struct(fields(body))
        } else {
            Shape::Enum(variants(body))
        };
        return Item {
            name: name.to_owned(),
            attributes: preceding_attributes(&source, &declaration),
            shape,
            defaults: default_impl(&source, name),
        };
    }
    panic!("missing Rust boundary definition: {name}")
}

fn preceding_attributes(source: &str, declaration: &str) -> Vec<String> {
    for (offset, _) in source.match_indices("#[") {
        let (attributes, rest) = take_attributes(&source[offset..]);
        if rest.starts_with(declaration) {
            return attributes;
        }
    }
    Vec::new()
}

fn fields(body: &str) -> Vec<Field> {
    split_top(body, ',')
        .into_iter()
        .filter(|segment| !segment.trim().is_empty())
        .map(field)
        .collect()
}

fn field(segment: &str) -> Field {
    let (attributes, rest) = take_attributes(segment);
    let rest = rest.strip_prefix("pub ").unwrap_or(rest);
    let (name, ty) = rest
        .split_once(':')
        .unwrap_or_else(|| panic!("invalid Rust field: {rest}"));
    Field {
        name: name.trim().to_owned(),
        ty: ty.trim().to_owned(),
        attributes,
    }
}

fn variants(body: &str) -> Vec<Variant> {
    split_top(body, ',')
        .into_iter()
        .filter(|segment| !segment.trim().is_empty())
        .map(variant)
        .collect()
}

fn variant(segment: &str) -> Variant {
    let (attributes, rest) = take_attributes(segment);
    let rest = rest.trim();
    let Some((name, tail)) = rest.split_once('{') else {
        let plain = rest.chars().all(|ch| ch.is_alphanumeric() || ch == '_');
        assert!(plain, "unsupported Rust variant: {rest}");
        return Variant {
            name: rest.to_owned(),
            attributes,
            fields: Vec::new(),
        };
    };
    let inner = tail
        .trim_end()
        .strip_suffix('}')
        .unwrap_or_else(|| panic!("unterminated Rust variant: {rest}"));
    Variant {
        name: name.trim().to_owned(),
        attributes,
        fields: fields(inner),
    }
}

fn default_impl(source: &str, name: &str) -> Vec<(String, String)> {
    let header = format!("impl Default for {name} {{");
    let Some(block) = body_after(source, &header) else {
        return Vec::new();
    };
    let Some(function) = body_after(block, "-> Self {") else {
        return Vec::new();
    };
    let Some(literal) = body_after(function, "Self {") else {
        return Vec::new();
    };
    split_top(literal, ',')
        .into_iter()
        .filter_map(|entry| entry.split_once(':'))
        .map(|(field, expression)| (field.trim().to_owned(), expression.trim().to_owned()))
        .collect()
}
