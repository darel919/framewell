use std::fs;

use super::items::{Item, declared, item};
use super::kotlin::{emit, file};
use super::types::kotlin_name;

const ENGINE_SOURCE: &str = "ease.rs";

pub fn read_sources(directory: &str) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, fs::read_to_string(&path).unwrap())
        })
        .collect();
    files.sort();
    files
}

pub fn parse(files: &[(String, String)]) -> Vec<Item> {
    files
        .iter()
        .flat_map(|(_, text)| {
            declared(text)
                .into_iter()
                .map(move |name| item(text, &name))
        })
        .collect()
}

pub fn emitted<'a>(files: &[(String, String)], items: &'a [Item]) -> Vec<&'a Item> {
    let engine: Vec<String> = files
        .iter()
        .filter(|(name, _)| name == ENGINE_SOURCE)
        .flat_map(|(_, text)| declared(text))
        .collect();
    items
        .iter()
        .filter(|item| !engine.contains(&item.name))
        .collect()
}

fn constant(declaration: &str) -> String {
    let (name, rest) = declaration
        .split_once(':')
        .unwrap_or_else(|| panic!("invalid Rust constant: {declaration}"));
    let (ty, value) = rest
        .trim_end_matches(';')
        .split_once('=')
        .unwrap_or_else(|| panic!("invalid Rust constant: {declaration}"));
    let (ty, value) = (ty.trim(), value.trim());
    let value = match ty {
        "u32" => value.replace('_', ""),
        "&str" => value.to_owned(),
        other => panic!("unsupported Rust constant type: {other}"),
    };
    format!("const val {} = {value}\n", name.trim())
}

fn constants(files: &[(String, String)]) -> String {
    files
        .iter()
        .flat_map(|(_, text)| text.lines())
        .filter_map(|line| line.strip_prefix("pub const "))
        .map(constant)
        .collect()
}

pub fn generate(files: &[(String, String)], items: &[Item]) -> String {
    let mut body = constants(files);
    body.push('\n');
    for item in emitted(files, items) {
        if kotlin_name(&item.name) != "String" {
            body.push_str(&emit(item, items));
        }
    }
    file("app.framewell.model", &[], &body)
}
