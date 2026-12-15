//! 对应 server/service/resultservice.go。
use atune_common::error::{AtuneError, AtuneResult};
use atune_common::time::now_string;
use atune_dao::runresultdao;
use atune_model::{Results, RunResult};
use atune_plugin::global_client;

use crate::commands::*;

pub fn process_result(task_id: i32, result: &atune_plugin::CmdResult, command_type: &str) -> AtuneResult<String> {
    let status = if result.retcode == 0 { IS_SUCCESS_SUCCESS } else { IS_SUCCESS_FAIL };
    let row = RunResult {
        retcode: result.retcode,
        stdout: format!("{}{}", result.stdout, result.stderr),
        is_success: status.to_string(),
        ..RunResult::default()
    };
    runresultdao::update_result(task_id, &result.machine_uuid, command_type, &row)
        .map_err(|err| AtuneError::database(format!("更新命令执行结果失败: {}", err)))?;
    Ok(status.to_string())
}

pub fn delete_result(result_ids: &[i32]) -> AtuneResult<()> {
    if result_ids.is_empty() {
        return Err(AtuneError::invalid("请输入删除的ID"));
    }
    for id in result_ids {
        if let Err(err) = runresultdao::delete_result(*id) {
            atune_common::logger::error(&format!("{} 未删除成功: {}", id, err));
        }
    }
    Ok(())
}

pub fn update_result_status_to_running(task_id: i32, uuid: &str, command_type: &str) -> AtuneResult<()> {
    let row = RunResult {
        is_success: IS_SUCCESS_RUNNING.to_string(),
        start_time: now_string(),
        ..RunResult::default()
    };
    runresultdao::update_result(task_id, uuid, command_type, &row)
        .map_err(|err| AtuneError::database(format!("更新执行任务状态失败: {}", err)))
}

pub fn update_result_status_for_prepare(task_id: i32, uuid: &str, command_type: &str, status: &str) -> AtuneResult<()> {
    let row = RunResult {
        is_success: status.to_string(),
        end_time: now_string(),
        ..RunResult::default()
    };
    for kind in [command_type, COMMAND_TYPE_TUNE, COMMAND_TYPE_RESTORE] {
        runresultdao::update_result(task_id, uuid, kind, &row)
            .map_err(|err| AtuneError::database(format!("更新执行任务状态失败: {}", err)))?;
    }
    Ok(())
}

pub fn update_result_status_for_tune(task_id: i32, uuid: &str, command_type: &str, status: &str) -> AtuneResult<()> {
    let row = RunResult {
        is_success: status.to_string(),
        end_time: now_string(),
        ..RunResult::default()
    };
    runresultdao::update_result(task_id, uuid, command_type, &row)?;
    runresultdao::update_result(task_id, uuid, COMMAND_TYPE_RESTORE, &row)
        .map_err(|err| AtuneError::database(format!("更新执行任务状态失败: {}", err)))
}

pub fn update_result_status(task_id: i32, uuid: &str, command_type: &str, status: &str) -> AtuneResult<()> {
    let row = RunResult {
        is_success: status.to_string(),
        end_time: now_string(),
        ..RunResult::default()
    };
    runresultdao::update_result(task_id, uuid, command_type, &row)
        .map_err(|err| AtuneError::database(format!("更新执行任务状态失败: {}", err)))?;
    if command_type == COMMAND_TYPE_RESTORE {
        runresultdao::update_task_result_count(task_id)?;
    }
    Ok(())
}

pub fn search_result_by_task_id(task_id: &str) -> AtuneResult<Vec<Results>> {
    let uuids = runresultdao::get_result_uuid_by_task_id(task_id)?;
    if uuids.is_empty() {
        return Ok(Vec::new());
    }
    let client = global_client();
    let mut results = Vec::new();
    for uuid in uuids {
        let machine = match &client {
            Some(client) => client.machine_info_by_uuid(&uuid)?,
            None => atune_plugin::MachineNode::unknown(&uuid),
        };
        let rows = runresultdao::search_result(task_id, &uuid)?;
        results.push(Results {
            task_id: task_id.to_string(),
            machine_uuid: uuid,
            machine_ip: machine.ip,
            cpu_arch: machine.cpu_arch,
            os: machine.os,
            result: rows,
        });
    }
    Ok(results)
}
