use std::fmt::Write;

use super::defaults::{field_default, variant_defaults};
use super::items::{Field, Item, Shape, Variant, camel, serde_flag, wire_name};
use super::types::{kotlin_name, kotlin_type, parse_type};

const SERIALIZATION_IMPORTS: [(&str, &str); 5] = [
    ("@EncodeDefault", "kotlinx.serialization.EncodeDefault"),
    (
        "ExperimentalSerializationApi",
        "kotlinx.serialization.ExperimentalSerializationApi",
    ),
    ("@SerialName", "kotlinx.serialization.SerialName"),
    ("@Serializable", "kotlinx.serialization.Serializable"),
    (
        "@JsonClassDiscriminator",
        "kotlinx.serialization.json.JsonClassDiscriminator",
    ),
];

struct Param {
    name: String,
    ty: String,
    wire: String,
    skips_default: bool,
    default: Option<String>,
}

impl Param {
    fn render(&self) -> String {
        let mut text = String::new();
        if self.wire != self.name {
            write!(text, "@SerialName(\"{}\") ", self.wire).unwrap();
        }
        if self.skips_default {
            text.push_str("@EncodeDefault(EncodeDefault.Mode.NEVER) ");
        }
        write!(text, "val {}: {}", self.name, self.ty).unwrap();
        if let Some(default) = &self.default {
            write!(text, " = {default}").unwrap();
        }
        text
    }
}

fn members(name: &str) -> Option<&'static str> {
    match name {
        "Project" => Some(include_str!("members/Project.kt.in")),
        "Clip" => Some(include_str!("members/Clip.kt.in")),
        "Rate" => Some(include_str!("members/Rate.kt.in")),
        _ => None,
    }
}

fn param(field: &Field, rule: Option<&str>, default: Option<String>) -> Param {
    let name = camel(&field.name);
    Param {
        ty: kotlin_type(&parse_type(&field.ty), &name),
        wire: wire_name(&field.name, &field.attributes, rule),
        skips_default: serde_flag(&field.attributes, "skip_serializing_if"),
        name,
        default,
    }
}

fn data_class(item: &Item, fields: &[Field], items: &[Item]) -> String {
    let rule = item.field_rule();
    let params: Vec<Param> = fields
        .iter()
        .map(|field| {
            let default = field_default(item, field, items);
            param(field, rule.as_deref(), default)
        })
        .collect();
    let mut text = String::new();
    if params.iter().any(|param| param.skips_default) {
        text.push_str("@OptIn(ExperimentalSerializationApi::class)\n");
    }
    writeln!(
        text,
        "@Serializable\ndata class {}(",
        kotlin_name(&item.name)
    )
    .unwrap();
    for param in &params {
        writeln!(text, "    {},", param.render()).unwrap();
    }
    let tail = match members(&item.name) {
        Some(body) => format!(") {{\n{body}}}\n\n"),
        None => ")\n\n".to_owned(),
    };
    text.push_str(&tail);
    text
}

fn enum_class(item: &Item, variants: &[Variant]) -> String {
    let plain = variants.iter().all(|variant| variant.fields.is_empty());
    assert!(
        plain,
        "enum {} needs a serde tag to carry fields",
        item.name
    );
    let names: Vec<String> = variants
        .iter()
        .map(|variant| item.variant_wire(variant))
        .collect();
    format!(
        "@Serializable\nenum class {} {{ {} }}\n\n",
        kotlin_name(&item.name),
        names.join(", ")
    )
}

fn variant_params(item: &Item, variant: &Variant, items: &[Item]) -> String {
    let rule = item.field_rule();
    let fixed = variant_defaults(item, variant);
    let mut ordered: Vec<(usize, &Field)> = variant.fields.iter().enumerate().collect();
    ordered.sort_by_key(|(_, field)| serde_flag(&field.attributes, "default"));
    let params: Vec<String> = ordered
        .into_iter()
        .map(|(index, field)| {
            let default = match &fixed {
                Some(values) => Some(values[index].clone()),
                None => field_default(item, field, items),
            };
            param(field, rule.as_deref(), default).render()
        })
        .collect();
    params.join(", ")
}

fn tagged_enum(item: &Item, tag: &str, variants: &[Variant], items: &[Item]) -> String {
    let name = kotlin_name(&item.name);
    let mut text = format!(
        "@OptIn(ExperimentalSerializationApi::class)\n@Serializable\n@JsonClassDiscriminator(\"{tag}\")\nsealed interface {name} {{\n"
    );
    for variant in variants {
        writeln!(
            text,
            "    @Serializable @SerialName(\"{}\") data class {}({}) : {name}",
            item.variant_wire(variant),
            variant.name,
            variant_params(item, variant, items)
        )
        .unwrap();
    }
    text.push_str("}\n\n");
    text
}

pub fn emit(item: &Item, items: &[Item]) -> String {
    match &item.shape {
        Shape::Struct(fields) => data_class(item, fields, items),
        Shape::Enum(variants) => match item.tag() {
            Some(tag) => tagged_enum(item, &tag, variants, items),
            None => enum_class(item, variants),
        },
    }
}

pub fn file(package: &str, extra_imports: &[&str], body: &str) -> String {
    let mut imports: Vec<&str> = extra_imports.to_vec();
    for (needle, import) in SERIALIZATION_IMPORTS {
        if body.contains(needle) {
            imports.push(import);
        }
    }
    imports.sort_unstable();
    let lines: Vec<String> = imports
        .into_iter()
        .map(|import| format!("import {import}"))
        .collect();
    format!("package {package}\n\n{}\n\n{body}", lines.join("\n"))
}
