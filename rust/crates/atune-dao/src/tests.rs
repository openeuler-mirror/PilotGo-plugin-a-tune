//! DAO 行为测试，使用内存表验证与原 GORM 查询一致的语义。
use atune_common::pagination::PaginationQ;
use atune_db::with_db;
use atune_model::{AtuneClient, RunResult, Tasks, Tunes};

use crate::{atunemanagedao, runresultdao, taskdao, tunedao};

pub fn reset_store() {
    with_db(|db| db.reset());
}

pub fn seed_tune() -> i32 {
    reset_store();
