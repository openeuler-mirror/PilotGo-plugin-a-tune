//! 内存表存储。原项目使用 MySQL；Rust 侧在无 MySQL 驱动的依赖约束下用内存表提供等价 CRUD。
use std::collections::HashMap;
use std::sync::Mutex;

use once_cell::sync::Lazy;

use atune_model::{AtuneClient, RunResult, Tasks, Tunes, TuningResults};

#[derive(Debug, Default)]
pub struct Database {
    pub tunes: Vec<Tunes>,
    pub run_results: Vec<RunResult>,
    pub tasks: Vec<Tasks>,
    pub atune_clients: Vec<AtuneClient>,
    pub tuning_results: Vec<TuningResults>,
    pub next_ids: HashMap<String, i32>,
    pub initialized: bool,
}

impl Database {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next_id(&mut self, table: &str) -> i32 {
        let entry = self.next_ids.entry(table.to_string()).or_insert(0);
        *entry += 1;
        *entry
    }

    pub fn count(&self, table: &str) -> usize {
        match table {
            "tunes" => self.tunes.len(),
            "tasks" => self.tasks.len(),
            "run_results" => self.run_results.len(),
            "atune_clients" => self.atune_clients.len(),
            "tuning_results" => self.tuning_results.len(),
            _ => 0,
        }
    }

    pub fn reset(&mut self) {
        self.tunes.clear();
        self.run_results.clear();
        self.tasks.clear();
        self.atune_clients.clear();
        self.tuning_results.clear();
        self.next_ids.clear();
        self.initialized = false;
    }
}

static DB: Lazy<Mutex<Database>> = Lazy::new(|| Mutex::new(Database::new()));

pub fn with_db<T>(f: impl FnOnce(&mut Database) -> T) -> T {
    let mut guard = DB.lock().unwrap_or_else(|err| err.into_inner());
    f(&mut guard)
}

pub fn mark_initialized() {
    with_db(|db| db.initialized = true);
}

pub fn reset() {
    with_db(|db| db.reset());
}

pub fn counts() -> Vec<(String, usize)> {
    with_db(|db| {
        vec![
            ("tunes".to_string(), db.tunes.len()),
            ("tasks".to_string(), db.tasks.len()),
            ("run_results".to_string(), db.run_results.len()),
            ("atune_clients".to_string(), db.atune_clients.len()),
            ("tuning_results".to_string(), db.tuning_results.len()),
        ]
    })
}
