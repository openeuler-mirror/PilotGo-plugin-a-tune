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
    let tune = Tunes {
        tune_name: "nginx".to_string(),
        custom_name: "web".to_string(),
        description: "nginx tuning".to_string(),
        work_directory: "cd /tmp/tune/nginx".to_string(),
        prepare: "sh prepare.sh".to_string(),
        tune: "atune-adm tuning".to_string(),
        restore: "atune-adm tuning --restore".to_string(),
        ..Tunes::default()
    };
    tunedao::save_tune(&tune).unwrap();
    with_db(|db| db.tunes[0].id)
