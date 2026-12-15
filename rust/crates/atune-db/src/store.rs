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
