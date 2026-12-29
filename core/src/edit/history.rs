use super::EditError;
use super::library::mark_source_changed;
use super::rules::{not_found, position_of};
use super::voiceover_history::{keep_sequence_recordings, restore_take_media, take_media_ids};
use crate::model::{Project, Sequence, validate};
use std::io::{self, Write};

const DEFAULT_BYTE_BUDGET: usize = 16 << 20;
const UNMEASURABLE: &str = "the project could not be measured for undo";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    Project,
    Sequence(String),
}

#[derive(Debug, Clone)]
struct Entry {
    scope: Scope,
    snapshot: Project,
    bytes: usize,
}

impl Entry {
    fn of(scope: Scope, snapshot: Project) -> Option<Self> {
        approximate_bytes(&snapshot).map(|bytes| Self {
            scope,
            snapshot,
            bytes,
        })
    }

    fn visible_in(&self, sequence_id: &str) -> bool {
        match &self.scope {
            Scope::Project => true,
            Scope::Sequence(id) => id == sequence_id,
        }
    }
}

#[derive(Debug, Clone, Default)]
struct Ledger {
    entries: Vec<Entry>,
    bytes: usize,
}

impl Ledger {
    fn push(&mut self, entry: Entry) {
        self.bytes += entry.bytes;
        self.entries.push(entry);
    }

    fn remove(&mut self, index: usize) {
        let entry = self.entries.remove(index);
        self.bytes -= entry.bytes;
    }

    fn trim(&mut self, limit: usize, byte_budget: usize) {
        while self.entries.len() > limit || self.bytes > byte_budget {
            self.remove(0);
        }
    }

    fn retain(&mut self, keep: impl Fn(&Entry) -> bool) {
        self.entries.retain(keep);
        self.bytes = self.entries.iter().map(|entry| entry.bytes).sum();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stack {
    Undo,
    Redo,
}

impl Stack {
    fn opposite(self) -> Self {
        match self {
            Self::Undo => Self::Redo,
            Self::Redo => Self::Undo,
        }
    }
}

#[derive(Debug)]
pub struct Step {
    from: Stack,
    index: usize,
    project: Project,
    inverse: Entry,
}

impl Step {
    pub fn project(&self) -> &Project {
        &self.project
    }
}

#[derive(Debug, Clone)]
pub struct History {
    limit: usize,
    byte_budget: usize,
    undo: Ledger,
    redo: Ledger,
}

impl History {
    pub fn new(limit: usize) -> Self {
        Self::with_byte_budget(limit, DEFAULT_BYTE_BUDGET)
    }

    pub fn with_byte_budget(limit: usize, byte_budget: usize) -> Self {
        Self {
            limit,
            byte_budget,
            undo: Ledger::default(),
            redo: Ledger::default(),
        }
    }

    pub fn can_undo(&self, sequence_id: &str) -> bool {
        self.undo
            .entries
            .iter()
            .any(|entry| entry.visible_in(sequence_id))
    }

    pub fn can_redo(&self, sequence_id: &str) -> bool {
        self.redo
            .entries
            .iter()
            .any(|entry| entry.visible_in(sequence_id))
    }

    pub fn record(&mut self, scope: Scope, before: Project) {
        self.redo.retain(|entry| entry.scope != scope);
        if let Some(entry) = Entry::of(scope, before) {
            self.push(Stack::Undo, entry);
        }
    }

    pub fn prepare_undo(
        &self,
        current: &Project,
        sequence_id: &str,
    ) -> Result<Option<Step>, EditError> {
        self.prepare(Stack::Undo, current, sequence_id)
    }

    pub fn prepare_redo(
        &self,
        current: &Project,
        sequence_id: &str,
    ) -> Result<Option<Step>, EditError> {
        self.prepare(Stack::Redo, current, sequence_id)
    }

    pub fn forget_missing_sequences(&mut self, project: &Project) {
        let exists = |scope: &Scope| match scope {
            Scope::Project => true,
            Scope::Sequence(id) => project.sequence(id).is_some(),
        };
        self.undo.retain(|entry| exists(&entry.scope));
        self.redo.retain(|entry| exists(&entry.scope));
    }

    pub fn commit(&mut self, step: Step) -> Project {
        let Step {
            from,
            index,
            project,
            inverse,
        } = step;
        self.stack_mut(from).remove(index);
        self.push(from.opposite(), inverse);
        project
    }

    fn prepare(
        &self,
        from: Stack,
        current: &Project,
        sequence_id: &str,
    ) -> Result<Option<Step>, EditError> {
        let ledger = self.stack(from);
        let Some(index) = ledger
            .entries
            .iter()
            .rposition(|entry| entry.visible_in(sequence_id))
        else {
            return Ok(None);
        };
        let entry = &ledger.entries[index];
        let mut project = current.clone();
        restore(&mut project, &entry.snapshot, &entry.scope)?;
        let inverse = Entry::of(entry.scope.clone(), current.clone())
            .ok_or(EditError::Invalid(UNMEASURABLE))?;
        Ok(Some(Step {
            from,
            index,
            project,
            inverse,
        }))
    }

    fn push(&mut self, stack: Stack, entry: Entry) {
        if self.limit == 0 {
            return;
        }
        let (limit, byte_budget) = (self.limit, self.byte_budget);
        let ledger = self.stack_mut(stack);
        ledger.push(entry);
        ledger.trim(limit, byte_budget);
    }

    fn stack(&self, stack: Stack) -> &Ledger {
        match stack {
            Stack::Undo => &self.undo,
            Stack::Redo => &self.redo,
        }
    }

    fn stack_mut(&mut self, stack: Stack) -> &mut Ledger {
        match stack {
            Stack::Undo => &mut self.undo,
            Stack::Redo => &mut self.redo,
        }
    }
}

fn restore(project: &mut Project, snapshot: &Project, scope: &Scope) -> Result<(), EditError> {
    let previous_slot = active_slot(project);
    match scope {
        Scope::Project => restore_library(project, snapshot),
        Scope::Sequence(id) => restore_body(project, snapshot, id)?,
    }
    keep_active_sequence(project, previous_slot);
    validate(project).map_err(EditError::Invalid)
}

fn active_slot(project: &Project) -> usize {
    project
        .sequences
        .iter()
        .position(|s| s.id == project.active_sequence_id)
        .unwrap_or(0)
}

fn restore_body(
    project: &mut Project,
    snapshot: &Project,
    sequence_id: &str,
) -> Result<(), EditError> {
    let source = snapshot
        .sequence(sequence_id)
        .ok_or_else(|| not_found("sequence", sequence_id))?;
    let slot = position_of(&project.sequences, "sequence", sequence_id, |s| {
        s.id.as_str()
    })?;
    let target = &mut project.sequences[slot];
    let departed = take_media_ids(target);
    target.fps_num = source.fps_num;
    target.fps_den = source.fps_den;
    target.width = source.width;
    target.height = source.height;
    target.colour_policy = source.colour_policy.clone();
    target.tracks = source.tracks.clone();
    target.markers = source.markers.clone();
    target.revision += 1;
    restore_take_media(project, snapshot, source, &departed);
    Ok(())
}

fn restore_library(project: &mut Project, snapshot: &Project) {
    project.name = snapshot.name.clone();
    project.renderer = snapshot.renderer;
    project.new_visual_clip_size = snapshot.new_visual_clip_size;
    for previous in &snapshot.media {
        if project.media.iter().find(|media| media.id == previous.id) != Some(previous) {
            mark_source_changed(project, &previous.id);
        }
    }
    keep_sequence_recordings(project, snapshot);
    project.bins = snapshot.bins.clone();
    project
        .sequences
        .retain(|s| snapshot.sequence(&s.id).is_some());
    for sequence in &mut project.sequences {
        if let Some(source) = snapshot.sequence(&sequence.id) {
            sequence.name = source.name.clone();
        }
    }
    for (index, source) in snapshot.sequences.iter().enumerate() {
        if project.sequence(&source.id).is_none() {
            insert_sequence(project, index, source);
        }
    }
}

fn insert_sequence(project: &mut Project, index: usize, source: &Sequence) {
    let index = index.min(project.sequences.len());
    project.sequences.insert(index, source.clone());
}

fn keep_active_sequence(project: &mut Project, previous_slot: usize) {
    if project.sequence(&project.active_sequence_id).is_some() {
        return;
    }
    let last = project.sequences.len().saturating_sub(1);
    project.active_sequence_id = project
        .sequences
        .get(previous_slot.min(last))
        .map(|s| s.id.clone())
        .unwrap_or_default();
}

fn approximate_bytes(project: &Project) -> Option<usize> {
    let mut counter = ByteCounter(0);
    serde_json::to_writer(&mut counter, project)
        .ok()
        .map(|()| counter.0)
}

struct ByteCounter(usize);

impl Write for ByteCounter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.0 += buffer.len();
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
