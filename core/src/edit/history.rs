use crate::model::Project;
use std::collections::VecDeque;
use std::io::{self, Write};

const DEFAULT_BYTE_BUDGET: usize = 16 << 20;

#[derive(Debug, Clone)]
struct Snapshot {
    project: Project,
    bytes: usize,
}

#[derive(Debug, Clone)]
pub struct History {
    limit: usize,
    byte_budget: usize,
    undo: VecDeque<Snapshot>,
    undo_bytes: usize,
    redo: Vec<Project>,
}

impl History {
    pub fn new(limit: usize) -> Self {
        Self::with_byte_budget(limit, DEFAULT_BYTE_BUDGET)
    }

    pub fn with_byte_budget(limit: usize, byte_budget: usize) -> Self {
        Self {
            limit,
            byte_budget,
            undo: VecDeque::new(),
            undo_bytes: 0,
            redo: Vec::new(),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn peek_undo(&self) -> Option<&Project> {
        self.undo.back().map(|snapshot| &snapshot.project)
    }

    pub fn peek_redo(&self) -> Option<&Project> {
        self.redo.last()
    }

    pub fn record(&mut self, before: Project) {
        self.redo.clear();
        self.push_undo(before);
    }

    pub fn undo(&mut self, current: &mut Project) -> bool {
        let Some(previous) = self.undo.pop_back() else {
            return false;
        };
        self.undo_bytes -= previous.bytes;
        self.redo.push(std::mem::replace(current, previous.project));
        true
    }

    pub fn redo(&mut self, current: &mut Project) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.push_undo(std::mem::replace(current, next));
        true
    }

    fn push_undo(&mut self, project: Project) {
        if self.limit == 0 {
            return;
        }
        let Some(bytes) = approximate_bytes(&project) else {
            return;
        };
        self.undo_bytes += bytes;
        self.undo.push_back(Snapshot { project, bytes });
        self.trim();
    }

    fn trim(&mut self) {
        while self.undo.len() > self.limit || self.undo_bytes > self.byte_budget {
            let Some(oldest) = self.undo.pop_front() else {
                break;
            };
            self.undo_bytes -= oldest.bytes;
        }
    }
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
