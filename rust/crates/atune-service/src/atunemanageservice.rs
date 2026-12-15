//! 对应 server/service/atunemanageservice.go。
use atune_common::error::{AtuneError, AtuneResult};
use atune_dao::atunemanagedao;
use atune_model::AtuneClient;
use atune_plugin::CmdResult;

use crate::commands::{COMMAND_INSTALL_TYPE, COMMAND_UNINSTALL_TYPE, RESULT_OPT_MSG};

pub fn atune_manage(result: &CmdResult, command_type: &str) -> AtuneResult<()> {
