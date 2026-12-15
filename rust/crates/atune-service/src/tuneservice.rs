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

