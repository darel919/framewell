use super::EditError;
use super::rules::{not_found, position_of};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stack {
    Undo,
    Redo,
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
    undo: Vec<Entry>,
    undo_bytes: usize,
    redo: Vec<Entry>,
}

impl History {
    pub fn new(limit: usize) -> Self {
        Self::with_byte_budget(limit, DEFAULT_BYTE_BUDGET)
    }

    pub fn with_byte_budget(limit: usize, byte_budget: usize) -> Self {
        Self {
            limit,
            byte_budget,
            undo: Vec::new(),
            undo_bytes: 0,
            redo: Vec::new(),
        }
    }

    pub fn can_undo(&self, sequence_id: &str) -> bool {
        self.undo.iter().any(|entry| entry.visible_in(sequence_id))
    }

    pub fn can_redo(&self, sequence_id: &str) -> bool {
        self.redo.iter().any(|entry| entry.visible_in(sequence_id))
    }

    pub fn record(&mut self, scope: Scope, before: Project) {
        self.redo.retain(|entry| entry.scope != scope);
        if let Some(entry) = Entry::of(scope, before) {
            self.push_undo(entry);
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
        self.undo_bytes = self.undo.iter().map(|entry| entry.bytes).sum();
    }

    pub fn commit(&mut self, step: Step) -> Project {
        let Step {
            from,
            index,
            project,
            inverse,
        } = step;
        let entry = self.stack_mut(from).remove(index);
        match from {
            Stack::Undo => {
                self.undo_bytes -= entry.bytes;
                self.redo.push(inverse);
            }
            Stack::Redo => self.push_undo(inverse),
        }
        project
    }

    fn prepare(
        &self,
        from: Stack,
        current: &Project,
        sequence_id: &str,
    ) -> Result<Option<Step>, EditError> {
        let stack = self.stack(from);
        let Some(index) = stack
            .iter()
            .rposition(|entry| entry.visible_in(sequence_id))
        else {
            return Ok(None);
        };
        let entry = &stack[index];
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

    fn push_undo(&mut self, entry: Entry) {
        if self.limit == 0 {
            return;
        }
        self.undo_bytes += entry.bytes;
        self.undo.push(entry);
        self.trim();
    }

    fn trim(&mut self) {
        while self.undo.len() > self.limit || self.undo_bytes > self.byte_budget {
            let oldest = self.undo.remove(0);
            self.undo_bytes -= oldest.bytes;
        }
    }

    fn stack(&self, stack: Stack) -> &Vec<Entry> {
        match stack {
            Stack::Undo => &self.undo,
            Stack::Redo => &self.redo,
        }
    }

    fn stack_mut(&mut self, stack: Stack) -> &mut Vec<Entry> {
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
    target.fps_num = source.fps_num;
    target.fps_den = source.fps_den;
    target.width = source.width;
    target.height = source.height;
    target.tracks = source.tracks.clone();
    target.markers = source.markers.clone();
    target.revision += 1;
    Ok(())
}

fn restore_library(project: &mut Project, snapshot: &Project) {
    project.name = snapshot.name.clone();
    project.media = snapshot.media.clone();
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
