#[path = "../boundary/command.rs"]
mod command;
#[cfg(test)]
#[path = "../boundary/coverage.rs"]
mod coverage;
#[path = "../boundary/defaults.rs"]
mod defaults;
#[path = "../boundary/effect_declarations.rs"]
mod effect_declarations;
#[path = "../boundary/items.rs"]
mod items;
#[path = "../boundary/kotlin.rs"]
mod kotlin;
#[path = "../boundary/model.rs"]
mod model;
#[path = "../boundary/source.rs"]
mod source;
#[path = "../boundary/types.rs"]
mod types;

use framewell_core::{edit::Command, model::Project, render::effects::builtin_effects};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn write(root: &Path, relative: &str, contents: impl AsRef<[u8]>) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("output file has a directory")).unwrap();
    fs::write(path, contents).unwrap();
}

fn write_kotlin(output: &Path) {
    let kotlin = output.join("kotlin");
    if kotlin.exists() {
        fs::remove_dir_all(&kotlin).unwrap();
    }
    let files = model::read_sources("src/model");
    let items = model::parse(&files);
    let command_source = read("src/edit/command.rs");
    let ease_source = read("src/model/ease.rs");
    let engine = command::generate(&command_source, &ease_source, &items);
    write(&kotlin, "app/framewell/engine/Command.kt", engine);
    write(
        &kotlin,
        "app/framewell/model/Model.kt",
        model::generate(&files, &items),
    );
    write(
        &kotlin,
        "app/framewell/model/EffectDeclarations.kt",
        effect_declarations::generate(&builtin_effects()),
    );
}

fn write_fixtures(output: &Path) {
    let boundary = read("tests/fixtures/boundary_projects.json");
    let mut projects = vec![Project::default()];
    projects.extend(serde_json::from_str::<Vec<Project>>(&boundary).unwrap());
    write(
        output,
        "projects-rust.json",
        serde_json::to_vec(&projects).unwrap(),
    );
    let commands = read("tests/fixtures/commands.json");
    let commands: Vec<Command> = serde_json::from_str(&commands).unwrap();
    write(
        output,
        "commands-rust.json",
        serde_json::to_vec(&commands).unwrap(),
    );
}

fn main() {
    let output = PathBuf::from(env::args_os().nth(1).expect("missing output directory"));
    write_kotlin(&output);
    write_fixtures(&output);
}
