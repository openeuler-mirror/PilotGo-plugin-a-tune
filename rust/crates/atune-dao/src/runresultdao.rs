//! 对应 server/dao/runresultdao.go。
use atune_common::error::AtuneResult;
use atune_common::time::now_string;
use atune_db::with_db;
use atune_model::{RunResult, Tasks};

pub fn save_result(result: &RunResult) -> AtuneResult<()> {
    with_db(|db| {
        let mut row = result.clone();
        if row.id == 0 {
            row.id = db.next_id("run_result");
        }
        db.run_results.push(row);
    });
    Ok(())
}

pub fn update_task_result_count(task_id: i32) -> AtuneResult<()> {
    with_db(|db| {
        let success_count = db
            .run_results
            .iter()
            .filter(|row| {
                row.task_id == task_id
                    && row.command_type == "restore"
                    && row.is_success == "success"
            })
            .count() as i32;
        if let Some(task) = db.tasks.iter_mut().find(|task| task.id == task_id) {
            task.success_count = success_count;
            task.update_time = now_string();
        }
    });
    Ok(())
}

pub fn update_result(task_id: i32, machine_uuid: &str, command_type: &str, result: &RunResult) -> AtuneResult<()> {
    with_db(|db| {
        if let Some(row) = db.run_results.iter_mut().find(|row| {
            row.task_id == task_id
                && row.machine_uuid == machine_uuid
                && row.command_type == command_type
        }) {
            if !result.is_success.is_empty() {
                row.is_success = result.is_success.clone();
            }
            if !result.start_time.is_empty() {
                row.start_time = result.start_time.clone();
            }
            if !result.end_time.is_empty() {
                row.end_time = result.end_time.clone();
            }
            if !result.stdout.is_empty() {
                row.stdout = result.stdout.clone();
            }
            if result.retcode != 0 {
                row.retcode = result.retcode;
            }
        }
    });
    Ok(())
}

pub fn delete_result(result_id: i32) -> AtuneResult<()> {
    with_db(|db| {
        db.run_results.retain(|row| row.id != result_id);
    });
    Ok(())
}

pub fn search_result(task_id: &str, machine_uuid: &str) -> AtuneResult<Vec<RunResult>> {
    let task_id = task_id.parse::<i32>().unwrap_or_default();
    let rows = with_db(|db| {
        db.run_results
            .iter()
            .filter(|row| row.task_id == task_id && row.machine_uuid == machine_uuid)
            .cloned()
            .collect::<Vec<_>>()
    });
    Ok(rows)
}

pub fn get_result_uuid_by_task_id(task_id: &str) -> AtuneResult<Vec<String>> {
    let task_id = task_id.parse::<i32>().unwrap_or_default();
    let mut uuids: Vec<String> = Vec::new();
    with_db(|db| {
        for row in db.run_results.iter().filter(|row| row.task_id == task_id) {
            if !uuids.contains(&row.machine_uuid) {
                uuids.push(row.machine_uuid.clone());
            }
        }
    });
    Ok(uuids)
}

pub fn get_result_by_task_id_and_uuid(task_id: i32, machine_uuid: &str, command_type: &str) -> AtuneResult<String> {
    let stdout = with_db(|db| {
        db.run_results
            .iter()
            .find(|row| {
                row.task_id == task_id
                    && row.machine_uuid == machine_uuid
                    && row.command_type == command_type
            })
            .map(|row| row.stdout.clone())
            .unwrap_or_default()
    });
    Ok(stdout)
}

pub fn all_results() -> Vec<RunResult> {
    with_db(|db| db.run_results.clone())
}

pub fn task_results(task_id: i32) -> Vec<RunResult> {
    with_db(|db| db.run_results.iter().filter(|row| row.task_id == task_id).cloned().collect())
}

pub fn touch_task(task_id: i32, task: &Tasks) {
    with_db(|db| {
        if let Some(row) = db.tasks.iter_mut().find(|row| row.id == task_id) {
            row.task_status = task.task_status.clone();
            row.update_time = now_string();
        }
    });
}
