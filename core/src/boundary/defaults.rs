use super::items::{Field, Item, Shape, Variant, camel, serde_flag};
use super::source::split_top;
use super::types::{Ty, kotlin_name, kotlin_type, parse_type};

const FIELD_OVERRIDES: [(&str, &str, &str); 6] = [
    ("Project", "sequences", "listOf(Sequence())"),
    ("Sequence", "id", "FIRST_SEQUENCE_ID"),
    ("Sequence", "name", "\"Sequence 1\""),
    ("Marker", "color_argb", "0xFF3B82F6"),
    ("Rate", "num", "0"),
    ("Rate", "den", "1"),
];

const EFFECT_DEFAULTS: [(&str, &[&str]); 10] = [
    ("Eq", &["0f", "0f", "0f"]),
    ("Compressor", &["-18f", "3f", "10f", "120f", "0f"]),
    ("Reverb", &["0.5f", "0.25f"]),
    ("Delay", &["250f", "0.3f", "0.25f"]),
    ("Chorus", &["1.2f", "6f", "0.4f"]),
    ("Flanger", &["0.4f", "2f", "0.4f", "0.5f"]),
    ("Distortion", &["4f", "0.5f"]),
    ("Denoise", &["50f", "80f", "0f"]),
    ("Limiter", &["-1f", "50f"]),
    ("StereoWidth", &["1f"]),
];

pub fn field_default(owner: &Item, field: &Field, items: &[Item]) -> Option<String> {
    let overridden = FIELD_OVERRIDES
        .iter()
        .find(|(item, name, _)| *item == owner.name && *name == field.name);
    if let Some((_, _, value)) = overridden {
        return Some((*value).to_owned());
    }
    let ty = parse_type(&field.ty);
    let kotlin_field = camel(&field.name);
    if serde_flag(&owner.attributes, "default") {
        let written = owner.defaults.iter().find(|(name, _)| *name == field.name);
        return Some(match written {
            Some((_, expression)) => kotlin_default(expression, &ty, items),
            None => derived_default(&ty, &kotlin_field, items),
        });
    }
    serde_flag(&field.attributes, "default").then(|| derived_default(&ty, &kotlin_field, items))
}

pub fn variant_defaults(owner: &Item, variant: &Variant) -> Option<Vec<String>> {
    if owner.name != "AudioEffect" {
        return None;
    }
    let (_, values) = EFFECT_DEFAULTS
        .iter()
        .find(|(name, _)| *name == variant.name)
        .unwrap_or_else(|| panic!("missing Kotlin defaults for audio effect {}", variant.name));
    assert_eq!(
        values.len(),
        variant.fields.len(),
        "Kotlin defaults for audio effect {} do not match its Rust fields",
        variant.name
    );
    Some(values.iter().map(|value| (*value).to_owned()).collect())
}

fn variant_literal(item: &Item, variant: &Variant) -> String {
    let wire = item.variant_wire(variant);
    match kotlin_name(&item.name).as_str() {
        "String" => format!("\"{wire}\""),
        owner => format!("{owner}.{wire}"),
    }
}

fn find<'a>(items: &'a [Item], name: &str) -> &'a Item {
    items
        .iter()
        .find(|item| item.name == name)
        .unwrap_or_else(|| panic!("unknown Rust boundary type: {name}"))
}

fn type_default(item: &Item) -> String {
    let Shape::Enum(variants) = &item.shape else {
        return format!("{}()", kotlin_name(&item.name));
    };
    let default = variants
        .iter()
        .find(|variant| variant.is_default())
        .unwrap_or_else(|| panic!("enum {} has no #[default] variant", item.name));
    variant_literal(item, default)
}

fn enum_value(items: &[Item], owner: &str, name: &str) -> String {
    let item = find(items, owner);
    let Shape::Enum(variants) = &item.shape else {
        panic!("{owner} is not an enum");
    };
    let variant = variants
        .iter()
        .find(|variant| variant.name == name)
        .unwrap_or_else(|| panic!("{owner} has no variant {name}"));
    variant_literal(item, variant)
}

fn derived_default(ty: &Ty, field: &str, items: &[Item]) -> String {
    match ty {
        Ty::Option(_) => "null".to_owned(),
        Ty::List(_) => "emptyList()".to_owned(),
        Ty::Map(..) => "emptyMap()".to_owned(),
        Ty::Name(name) => match items.iter().find(|item| item.name == *name) {
            Some(item) => type_default(item),
            None => primitive_default(ty, field),
        },
    }
}

fn primitive_default(ty: &Ty, field: &str) -> String {
    let literal = match kotlin_type(ty, field).as_str() {
        "String" => "\"\"",
        "Boolean" => "false",
        "Float" => "0f",
        "Double" => "0.0",
        _ => "0",
    };
    literal.to_owned()
}

fn is_constant(text: &str) -> bool {
    text.starts_with(|ch: char| ch.is_ascii_uppercase())
        && text
            .chars()
            .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_')
}

fn number(expression: &str, ty: &Ty) -> String {
    let digits = expression.replace('_', "");
    let literal = digits.strip_suffix("f32").unwrap_or(&digits);
    let float = matches!(ty, Ty::Name(name) if name == "f32");
    if float && literal.parse::<f32>().is_ok() {
        return format!("{}f", literal.strip_suffix(".0").unwrap_or(literal));
    }
    let hexadecimal = literal
        .strip_prefix("0x")
        .is_some_and(|hex| u64::from_str_radix(hex, 16).is_ok());
    assert!(
        hexadecimal || literal.parse::<i64>().is_ok(),
        "unsupported default expression: {expression}"
    );
    literal.to_owned()
}

fn list_literal(inner: &str, ty: &Ty, items: &[Item]) -> String {
    let Ty::List(element) = ty else {
        panic!("array default on a field that is not a list: {inner}");
    };
    let repeated = split_top(inner, ';');
    let values: Vec<String> = if repeated.len() == 2 {
        let count: usize = repeated[1].trim().parse().expect("array length");
        vec![kotlin_default(repeated[0], element, items); count]
    } else {
        split_top(inner, ',')
            .into_iter()
            .map(|part| kotlin_default(part, element, items))
            .collect()
    };
    format!("listOf({})", values.join(", "))
}

pub fn kotlin_default(expression: &str, ty: &Ty, items: &[Item]) -> String {
    let expression = expression.trim();
    let expression = expression.strip_suffix(".into()").unwrap_or(expression);
    match expression {
        "String::new()" => return "\"\"".to_owned(),
        "Vec::new()" => return "emptyList()".to_owned(),
        "BTreeMap::new()" => return "emptyMap()".to_owned(),
        "None" => return "null".to_owned(),
        "true" | "false" => return expression.to_owned(),
        _ => {}
    }
    if expression.starts_with('"') {
        return expression.replace('$', "\\$");
    }
    if let Some(inner) = expression
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        return list_literal(inner, ty, items);
    }
    if let Some(owner) = expression.strip_suffix("::default()") {
        return type_default(find(items, owner));
    }
    if let Some((owner, variant)) = expression.split_once("::") {
        return enum_value(items, owner, variant);
    }
    if is_constant(expression) {
        return expression.to_owned();
    }
    number(expression, ty)
}
