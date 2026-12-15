//! 对应 server/service/taskservice.go。
use std::collections::HashMap;

use atune_common::error::{AtuneError, AtuneResult};
use atune_common::pagination::PaginationQ;
use atune_common::time::now_string;
use atune_dao::{runresultdao, taskdao};
use atune_model::{RunResult, TaskCommand, Tasks};
use atune_plugin::{global_client, Batch};

use crate::commands::*;
use crate::resultanalysis::result_analysis;
use crate::resultservice::*;

pub async fn run_task(
    task_id: i32,
    tune_id: i32,
    commands: HashMap<i32, TaskCommand>,
    machine_uuids: Vec<String>,
) -> AtuneResult<()> {
    if machine_uuids.is_empty() {
        return Err(AtuneError::invalid("机器uuid未选中"));
    }
    let command = commands
        .get(&tune_id)
        .cloned()
        .ok_or_else(|| AtuneError::not_found(format!("调优模板 {} 没有命令", tune_id)))?;
    let mut handles = Vec::new();
    for uuid in machine_uuids.iter().cloned() {
        let command = command.clone();
        handles.push(tokio::spawn(async move {
            run_machine(task_id, &uuid, &command).await;
        }));
    }
    tokio::spawn(async move {
        for handle in handles {
            let _ = handle.await;
        }
        if let Err(err) = update_task_status(task_id, TASK_END) {
            atune_common::logger::error(&format!("更新任务状态失败: {}", err));
        }
    });
    Ok(())
}

async fn run_machine(task_id: i32, uuid: &str, command: &TaskCommand) {
    let prepare = run_command_and_process_result(task_id, uuid, &command.prepare_command, COMMAND_TYPE_PREPARE).await;
    match prepare {
        Ok(status) if status != IS_SUCCESS_FAIL => {
            let _ = update_result_status(task_id, uuid, COMMAND_TYPE_PREPARE, IS_SUCCESS_SUCCESS);
        }
        _ => {
            let _ = update_result_status_for_prepare(task_id, uuid, COMMAND_TYPE_PREPARE, IS_SUCCESS_FAIL);
            return;
        }
    }
    let tune = run_command_and_process_result(task_id, uuid, &command.tune_command, COMMAND_TYPE_TUNE).await;
    match tune {
        Ok(status) if status != IS_SUCCESS_FAIL => {
            let _ = update_result_status(task_id, uuid, COMMAND_TYPE_TUNE, IS_SUCCESS_SUCCESS);
        }
        _ => {
            let _ = update_result_status_for_tune(task_id, uuid, COMMAND_TYPE_TUNE, IS_SUCCESS_FAIL);
            return;
        }
    }
    let restore = run_command_and_process_result(task_id, uuid, &command.restore_command, COMMAND_TYPE_RESTORE).await;
    match restore {
        Ok(status) if status != IS_SUCCESS_FAIL => {
            let _ = update_result_status(task_id, uuid, COMMAND_TYPE_RESTORE, IS_SUCCESS_SUCCESS);
        }
        _ => {
            let _ = update_result_status(task_id, uuid, COMMAND_TYPE_RESTORE, IS_SUCCESS_FAIL);
            return;
        }
    }
    if let Err(err) = result_analysis(task_id, uuid) {
        atune_common::logger::error(&format!("解析调优结果失败: {}", err));
    }
}

pub async fn run_command_and_process_result(
    task_id: i32,
    uuid: &str,
    command: &str,
    command_type: &str,
) -> AtuneResult<String> {
    update_result_status_to_running(task_id, uuid, command_type)?;
    let client = global_client().ok_or_else(|| AtuneError::remote("插件客户端尚未初始化"))?;
    let results = client.run_command(&Batch::one(uuid), command).await?;
    let first = results
        .first()
        .ok_or_else(|| AtuneError::remote("远程命令没有返回结果"))?;
    process_result(task_id, first, command_type)
}

pub fn query_task_lists(query: &PaginationQ) -> AtuneResult<(Vec<Tasks>, i64)> {
    taskdao::query_task_lists(query)
}

pub fn update_task_status(task_id: i32, status: &str) -> AtuneResult<()> {
    let task = Tasks {
        task_status: status.to_string(),
        update_time: now_string(),
        ..Tasks::default()
    };
    taskdao::update_task(task_id, &task)
        .map_err(|err| AtuneError::database(format!("保存执行任务状态失败: {}", err)))
}

pub fn save_task(task_name: &str, description: &str, uuids: &[String], tune_id: i32) -> AtuneResult<()> {
    let task = Tasks {
        task_name: task_name.to_string(),
        description: description.to_string(),
        tune_id,
        task_status: TASK_WAITING.to_string(),
        create_time: now_string(),
        uuid_count: uuids.len() as i32,
        ..Tasks::default()
    };
    let task_id = taskdao::save_task(&task)
        .map_err(|err| AtuneError::database(format!("保存执行任务失败: {}", err)))?;
    for uuid in uuids {
        for command_type in [COMMAND_TYPE_PREPARE, COMMAND_TYPE_TUNE, COMMAND_TYPE_RESTORE] {
            let row = RunResult::waiting(task_id, uuid, command_type);
            if let Err(err) = runresultdao::save_result(&row) {
                atune_common::logger::error(&format!("save result uuid failed: {}", err));
            }
        }
    }
    Ok(())
}

pub fn delete_task(task_ids: &[i32]) -> AtuneResult<()> {
    if task_ids.is_empty() {
        return Err(AtuneError::invalid("请输入任务ID"));
    }
    for id in task_ids {
        if let Err(err) = taskdao::delete_task(*id) {
            atune_common::logger::error(&format!("{} 未删除成功: {}", id, err));
        }
    }
    Ok(())
}

pub fn search_task(search: &str, query: &PaginationQ) -> AtuneResult<(Vec<Tasks>, i64)> {
    taskdao::search_task(search, query)
}
