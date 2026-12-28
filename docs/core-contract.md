# Core module contract

All times are `i64` microseconds. JSON is camelCase. The model is `core/src/model/mod.rs`; commands are `core/src/edit/command.rs`. Neither file may be changed by module authors.

## Project model (format 8)

- `Project { formatVersion, id, name, media, bins, activeSequenceId, sequences, nextId, newVisualClipSize }`. Media and bins are project-scoped. `newVisualClipSize` is optional and selects the default size for new visual clips: `fit`, `fillFrame`, `originalSize`, or `blurredBackground`. An absent value follows the app default.
- `sequences` is the only place timelines live. Each `Sequence { id, name, fpsNum, fpsDen, width, height, tracks, markers, revision }` owns its rational rate, raster, tracks and markers. `revision` increases on every successful timeline edit and on every undo or redo that restores the sequence body.
- `Clip.blurredBackground` marks a visual clip whose original-size foreground is rendered over its blurred, frame-filling background.
- `activeSequenceId` names the sequence shown in the editor. It is UI selection, not content: switching it is never recorded in undo history.
- Track, clip and marker ids are unique within a sequence. Media and sequence ids are unique project-wide.
- `model::validate(&Project)` must pass before a project is encoded, decoded, or restored from undo.
- Nested or compound clips are not modelled yet. Adding them means a new clip kind and a new `TimelineEdit` variant, not a change to the sequence container.

## Required public API

- `edit::apply(project: &mut Project, command: Command) -> Result<(), EditError>`; `EditError: Display`. A failed command leaves the project unchanged. A timeline command whose sequence id is unknown fails with `NotFound { entity: "sequence" }` and never falls back to the active sequence.
- `Command::Project(ProjectEdit)` covers media, bins, sequence creation, duplication, rename, removal, switching and the new visual clip size default. `Command::Timeline { sequenceId, ..TimelineEdit }` covers everything inside one sequence. `Command::timeline(sequence_id, edit)` builds the latter. `Command::undo_scope() -> Option<Scope>` returns `None` for `switchSequence`.
- `edit::History::new(limit)`, `History::with_byte_budget(limit, bytes)`, `record(&mut self, scope: Scope, before: Project)`, `prepare_undo(&self, current: &Project, sequence_id: &str) -> Result<Option<Step>, EditError>`, `prepare_redo(...)` with the same signature, `commit(&mut self, step: Step) -> Project`, `can_undo(sequence_id)`, `can_redo(sequence_id)`, `forget_missing_sequences(&Project)`. Undo and redo are two-phase: persist `step.project()` first, then `commit`, so a failed save leaves memory unchanged.
- `Scope::Project` entries are visible from every sequence. `Scope::Sequence(id)` entries are visible only from that sequence. Undo for one sequence restores only that sequence's body; it never changes another sequence. Recording a scope clears redo entries of the same scope. The stack is bounded by count and by approximate bytes.
- `store::ProjectStore::open(dir) -> Result<(ProjectStore, Project, OpenReport), StoreError>`, `save(&mut self, &Project) -> Result<(), StoreError>`, `create(dir, Project)`. `OpenReport { restored_from_backup: bool, read_only: bool }`.
- `store::relink::matches(media: &Media, name, size_bytes, modified_ms, edge_hash) -> bool`.
- `interchange::{to_edl(&Project, &Sequence) -> String, to_otio(&Project, &Sequence) -> String, to_fcpxml(&Project, &Sequence) -> String}`.
- `audio` and `render` and `pressure`: see the module briefs.

## Storage

- `project.json` is an envelope `{ crc, formatVersion, project }`. The crc covers the project bytes.
- Only `FORMAT_VERSION` projects are writable. Older formats and current-format projects with an unsupported schema are refused without changing the project file.
- Files saved by a newer format open read-only and are never written.
- A damaged current-format envelope can be restored from a valid backup. The damaged primary file is preserved, and the replacement is written atomically.
