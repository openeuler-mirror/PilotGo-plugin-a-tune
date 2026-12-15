//! 对应 server/service/tuneservice.go。
use std::collections::HashMap;

use atune_common::error::{AtuneError, AtuneResult};
use atune_common::pagination::PaginationQ;
use atune_common::time::now_string;
use atune_dao::tunedao;
use atune_model::{TaskCommand, Tunes};
use atune_plugin::{global_client, MachineNode};

pub fn get_command_by_id(tune_id: i32) -> AtuneResult<HashMap<i32, TaskCommand>> {
    tunedao::get_tune_command_by_id(tune_id)
}

pub fn query_tunes_no_paged() -> AtuneResult<Vec<Tunes>> {
    tunedao::query_tunes_no_paged()
}

pub fn query_tunes(query: &PaginationQ) -> AtuneResult<(Vec<Tunes>, i64)> {
    tunedao::query_tunes(query)
}

pub fn save_tune(tune: Tunes) -> AtuneResult<()> {
    if tune.tune_name.trim().is_empty() {
        return Err(AtuneError::invalid("内容为空，请检查输入内容"));
    }
    let row = Tunes {
        tune_name: tune.tune_name,
        custom_name: tune.custom_name,
        description: tune.description,
        create_time: now_string(),
        work_directory: tune.work_directory,
        prepare: tune.prepare,
        tune: tune.tune,
        restore: tune.restore,
        notes: tune.notes,
        ..Tunes::default()
    };
    tunedao::save_tune(&row)
}

pub fn delete_tune(tune_ids: &[i32]) -> AtuneResult<()> {
    if tune_ids.is_empty() {
        return Err(AtuneError::invalid("请输入调优模板ID"));
    }
    let mut not_deleted = Vec::new();
    for id in tune_ids {
        if tunedao::delete_tune(*id).is_err() {
            not_deleted.push(*id);
        }
    }
    if !not_deleted.is_empty() {
        return Err(AtuneError::database("模板已被任务绑定，不能删除"));
    }
    Ok(())
}

pub fn update_tune(tune: Tunes) -> AtuneResult<()> {
    let row = Tunes {
        description: tune.description,
        custom_name: tune.custom_name,
        update_time: now_string(),
        work_directory: tune.work_directory,
        prepare: tune.prepare,
        tune: tune.tune,
        restore: tune.restore,
        notes: tune.notes,
        ..Tunes::default()
    };
    tunedao::update_tune(&tune.tune_name, &row)
}

pub fn search_tune(search: &str, query: &PaginationQ) -> AtuneResult<(Vec<Tunes>, i64)> {
    tunedao::search_tune(search, query)
}

pub fn query_tune_machines() -> AtuneResult<Vec<MachineNode>> {
    let clients = tunedao::query_tune_machines()?;
    if clients.is_empty() {
        return Ok(Vec::new());
    }
    let client = global_client();
    let mut machines = Vec::new();
    for item in clients {
        let node = match &client {
            Some(client) => client.machine_info_by_uuid(&item.machine_uuid)?,
            None => MachineNode::unknown(&item.machine_uuid),
        };
        machines.push(node);
    }
    Ok(machines)
}
