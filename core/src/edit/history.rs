use crate::model::Project;
use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct History {
    limit: usize,
    undo: VecDeque<Project>,
    redo: Vec<Project>,
}

impl History {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            undo: VecDeque::new(),
            redo: Vec::new(),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn record(&mut self, before: Project) {
        self.redo.clear();
        self.push_undo(before);
    }

    pub fn undo(&mut self, current: &mut Project) -> bool {
        let Some(previous) = self.undo.pop_back() else {
            return false;
        };
        self.redo.push(std::mem::replace(current, previous));
        true
    }

    pub fn redo(&mut self, current: &mut Project) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.push_undo(std::mem::replace(current, next));
        true
    }

    fn push_undo(&mut self, snapshot: Project) {
        if self.limit == 0 {
            return;
        }
        if self.undo.len() >= self.limit {
            self.undo.pop_front();
        }
        self.undo.push_back(snapshot);
    }
}
