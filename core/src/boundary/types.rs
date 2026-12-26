use super::source::split_top;

pub enum Ty {
    Name(String),
    Option(Box<Ty>),
    List(Box<Ty>),
    Map(Box<Ty>, Box<Ty>),
}

pub fn parse_type(text: &str) -> Ty {
    let text = text.trim();
    if let Some(inner) = text
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        let element = split_top(inner, ';')[0];
        return Ty::List(Box::new(parse_type(element)));
    }
    let Some((wrapper, rest)) = text.split_once('<') else {
        return Ty::Name(text.to_owned());
    };
    let inner = rest
        .strip_suffix('>')
        .unwrap_or_else(|| panic!("unterminated Rust type: {text}"));
    let arguments: Vec<Ty> = split_top(inner, ',').into_iter().map(parse_type).collect();
    generic(
        wrapper.rsplit("::").next().unwrap_or(wrapper).trim(),
        arguments,
    )
}

fn generic(wrapper: &str, mut arguments: Vec<Ty>) -> Ty {
    match (wrapper, arguments.len()) {
        ("Option", 1) => Ty::Option(Box::new(arguments.remove(0))),
        ("Vec", 1) => Ty::List(Box::new(arguments.remove(0))),
        ("Box", 1) => arguments.remove(0),
        ("BTreeMap", 2) => {
            let value = arguments.remove(1);
            let key = arguments.remove(0);
            Ty::Map(Box::new(key), Box::new(value))
        }
        _ => panic!("unsupported Rust boundary type: {wrapper}"),
    }
}

pub fn kotlin_name(rust: &str) -> String {
    let name = match rust {
        "EasePreset" => "CorePreset",
        "TimelineEdit" => "Command",
        "ProjectEdit" => "ProjectCommand",
        "ColourTags" => "MediaColour",
        "Easing" => "String",
        other => other,
    };
    name.to_owned()
}

pub fn kotlin_type(ty: &Ty, field: &str) -> String {
    match ty {
        Ty::Option(inner) => format!("{}?", kotlin_type(inner, field)),
        Ty::List(inner) => format!("List<{}>", kotlin_type(inner, field)),
        Ty::Map(key, value) => format!(
            "Map<{}, {}>",
            kotlin_type(key, field),
            kotlin_type(value, field)
        ),
        Ty::Name(name) => leaf(name, field),
    }
}

fn leaf(name: &str, field: &str) -> String {
    let kotlin = match name {
        "String" => "String",
        "bool" => "Boolean",
        "f32" => "Float",
        "f64" => "Double",
        "u32" if field.ends_with("Argb") => "Long",
        "u8" | "u16" | "i8" | "i16" | "i32" | "u32" => "Int",
        "u64" | "i64" | "usize" | "isize" | "Us" => "Long",
        other if other.starts_with(|ch: char| ch.is_ascii_uppercase()) => {
            return kotlin_name(other);
        }
        other => panic!("unsupported Rust boundary type: {other}"),
    };
    kotlin.to_owned()
}
