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
}

#[test]
fn tune_crud_roundtrip() {
    let id = seed_tune();
    assert!(id > 0);
    let (page, total) = tunedao::query_tunes(&PaginationQ::default()).unwrap();
    assert_eq!(total, 1);
    assert_eq!(page.len(), 1);
    let commands = tunedao::get_tune_command_by_id(id).unwrap();
    assert!(commands.contains_key(&id));
}

#[test]
fn atune_client_lifecycle() {
    reset_store();
    let client = AtuneClient::new("uuid-1");
    assert!(!atunemanagedao::is_exist("uuid-1").unwrap());
    atunemanagedao::add_atune_client_list(&client).unwrap();
    assert!(atunemanagedao::is_exist("uuid-1").unwrap());
    atunemanagedao::delete_atune_client_list(&client).unwrap();
    assert!(!atunemanagedao::is_exist("uuid-1").unwrap());
}

#[test]
fn run_result_count_updates_task() {
    seed_tune();
    let task = Tasks { tune_id: 1, task_name: "t".to_string(), uuid_count: 1, ..Tasks::default() };
    let task_id = taskdao::save_task(&task).unwrap();
    let mut result = RunResult::waiting(task_id, "uuid-1", "环境恢复");
    result.is_success = "success".to_string();
    runresultdao::save_result(&result).unwrap();
    runresultdao::update_task_result_count(task_id).unwrap();
    let stored = taskdao::get_task(task_id).unwrap();
    assert_eq!(stored.success_count, 1);
}
