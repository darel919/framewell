use std::collections::BTreeSet;

use framewell_core::model::Project;
use serde_json::Value;

use super::items::{Field, Item, Shape, Variant, wire_name};
use super::model::{emitted, generate, parse, read_sources};
use super::types::{Ty, parse_type};

const FIXTURE: &str = include_str!("../../tests/fixtures/boundary_projects.json");

struct Coverage<'a> {
    items: &'a [Item],
    seen: BTreeSet<String>,
    problems: Vec<String>,
}

impl Coverage<'_> {
    fn visit(&mut self, value: &Value, ty: &Ty) {
        match ty {
            Ty::Option(inner) => {
                if !value.is_null() {
                    self.visit(value, inner);
                }
            }
            Ty::List(inner) => {
                for element in value.as_array().expect("a JSON array") {
                    self.visit(element, inner);
                }
            }
            Ty::Map(_, inner) => {
                for entry in value.as_object().expect("a JSON object").values() {
                    self.visit(entry, inner);
                }
            }
            Ty::Name(name) => {
                let items = self.items;
                if let Some(item) = items.iter().find(|item| item.name == *name) {
                    self.visit_item(value, item);
                }
            }
        }
    }

    fn visit_item(&mut self, value: &Value, item: &Item) {
        match &item.shape {
            Shape::Struct(fields) => self.visit_fields(value, item, &item.name, fields),
            Shape::Enum(variants) => self.visit_variant(value, item, variants),
        }
    }

    fn visit_fields(&mut self, value: &Value, item: &Item, owner: &str, fields: &[Field]) {
        let rule = item.field_rule();
        for field in fields {
            let wire = wire_name(&field.name, &field.attributes, rule.as_deref());
            if let Some(found) = value.get(wire.as_str()).filter(|found| !found.is_null()) {
                self.seen.insert(format!("{owner}.{wire}"));
                self.visit(found, &parse_type(&field.ty));
            }
        }
    }

    fn visit_variant(&mut self, value: &Value, item: &Item, variants: &[Variant]) {
        let name = match item.tag() {
            Some(tag) => value.get(tag.as_str()).and_then(Value::as_str),
            None => value.as_str(),
        };
        let found = variants
            .iter()
            .find(|variant| Some(item.variant_wire(variant).as_str()) == name);
        let Some(variant) = found else {
            self.problems
                .push(format!("{} has no variant {name:?}", item.name));
            return;
        };
        let owner = format!("{}::{}", item.name, variant.name);
        self.seen.insert(owner.clone());
        self.visit_fields(value, item, &owner, &variant.fields);
    }

    fn unseen(&self, item: &Item, owner: &str, fields: &[Field]) -> Vec<String> {
        let rule = item.field_rule();
        fields
            .iter()
            .map(|field| {
                let wire = wire_name(&field.name, &field.attributes, rule.as_deref());
                format!("{owner}.{wire}")
            })
            .filter(|key| !self.seen.contains(key))
            .collect()
    }

    fn missing(&self, required: &[&Item]) -> Vec<String> {
        let mut missing = self.problems.clone();
        for item in required {
            match &item.shape {
                Shape::Struct(fields) => missing.extend(self.unseen(item, &item.name, fields)),
                Shape::Enum(variants) => {
                    for variant in variants {
                        let owner = format!("{}::{}", item.name, variant.name);
                        if !variant.is_default() && !self.seen.contains(&owner) {
                            missing.push(owner.clone());
                        }
                        missing.extend(self.unseen(item, &owner, &variant.fields));
                    }
                }
            }
        }
        missing
    }
}

#[test]
fn boundary_fixture_is_what_rust_encodes() {
    let projects: Vec<Project> = serde_json::from_str(FIXTURE).expect("fixture decodes");
    let text = serde_json::to_string(&projects).expect("fixture encodes");
    let encoded: Value = serde_json::from_str(&text).expect("encoded projects are JSON");
    let expected: Value = serde_json::from_str(FIXTURE).expect("fixture is JSON");
    assert_eq!(encoded, expected);
}

#[test]
fn boundary_fixture_sets_every_state_field_and_variant() {
    let files = read_sources("src/model");
    let items = parse(&files);
    let fixture: Value = serde_json::from_str(FIXTURE).expect("fixture is JSON");
    let mut coverage = Coverage {
        items: &items,
        seen: BTreeSet::new(),
        problems: Vec::new(),
    };
    coverage.visit(
        &fixture,
        &Ty::List(Box::new(Ty::Name("Project".to_owned()))),
    );
    let missing = coverage.missing(&emitted(&files, &items));
    assert!(missing.is_empty(), "fixture misses: {missing:?}");
}

#[test]
fn every_public_model_constant_can_be_written_as_kotlin() {
    let files = read_sources("src/model");
    let items = parse(&files);
    let kotlin = generate(&files, &items);
    assert!(kotlin.contains("const val DEFAULT_GRAPHICS_WHITE_NITS = 203\n"));
}
