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
