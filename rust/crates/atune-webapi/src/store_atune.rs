//! 对应 web/src/store/atune.ts（pinia persist）。
use crate::types::Task;

#[derive(Debug, Clone, Default)]
pub struct AtuneStore {
    pub task_row: Option<Task>,
    pub persisted: bool,
}

impl AtuneStore {
    pub fn new() -> Self {
        Self { task_row: None, persisted: true }
    }

    pub fn set_task_row(&mut self, row: Task) {
        self.task_row = Some(row);
    }

    pub fn task_row(&self) -> Option<&Task> {
        self.task_row.as_ref()
    }

    pub fn clear_task_row(&mut self) {
        self.task_row = None;
    }

    pub fn persist_key(&self) -> &'static str {
        "atune"
    }

    pub fn progress(&self) -> i32 {
        self.task_row.as_ref().map(|row| row.progress()).unwrap_or(0)
    }
}
