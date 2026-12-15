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
