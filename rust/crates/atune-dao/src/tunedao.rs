//! 对应 server/dao/tunedao.go。
use std::collections::HashMap;

use atune_common::error::{AtuneError, AtuneResult};
use atune_common::pagination::PaginationQ;
use atune_db::with_db;
use atune_model::{AtuneClient, TaskCommand, Tunes};

use crate::helpers;

pub fn get_tune_command_by_id(tune_id: i32) -> AtuneResult<HashMap<i32, TaskCommand>> {
    let tune = with_db(|db| db.tunes.iter().find(|tune| tune.id == tune_id).cloned());
    match tune {
        Some(tune) => {
            let mut commands = HashMap::new();
            commands.insert(
