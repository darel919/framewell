# Core module contract

All times are `i64` microseconds. JSON is camelCase. The model is `core/src/model/mod.rs`; commands are `core/src/edit/command.rs`. Neither file may be changed by module authors.

## Required public API

- `edit::apply(project: &mut Project, command: Command) -> Result<(), EditError>`; `EditError: Display`. A failed command leaves the project unchanged.
- `edit::History::new(limit)`, `History::record(&mut self, before: Project)`, `undo(&mut self, current: &mut Project) -> bool`, `redo(&mut self, current: &mut Project) -> bool`. Bounded; record clears redo.
- `store::ProjectStore::open(dir) -> Result<(ProjectStore, Project, OpenReport), StoreError>`, `save(&mut self, &Project) -> Result<(), StoreError>`, `create(dir, Project)`. `OpenReport { restored_from_backup: bool, read_only: bool }`.
- `store::relink::matches(media: &Media, name, size_bytes, modified_ms, edge_hash) -> bool`.
- `interchange::{to_edl(&Project) -> String, to_otio(&Project) -> String, to_fcpxml(&Project) -> String}`.
- `audio` and `render` and `pressure`: see the module briefs.
