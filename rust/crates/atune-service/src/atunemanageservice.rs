//! 对应 server/service/atunemanageservice.go。
use atune_common::error::{AtuneError, AtuneResult};
use atune_dao::atunemanagedao;
use atune_model::AtuneClient;
use atune_plugin::CmdResult;

use crate::commands::{COMMAND_INSTALL_TYPE, COMMAND_UNINSTALL_TYPE, RESULT_OPT_MSG};

pub fn atune_manage(result: &CmdResult, command_type: &str) -> AtuneResult<()> {
    let client = AtuneClient::new(&result.machine_uuid);
    atune_common::logger::info(&format!("A-Tune 客户端安装状态: {:?}", result));
    let exists = atunemanagedao::is_exist(&result.machine_uuid)?;
    if !exists && command_type == COMMAND_INSTALL_TYPE && result_opt_stdout(result) {
        atunemanagedao::add_atune_client_list(&client)
            .map_err(|err| AtuneError::database(format!("保存结果失败: {}", err)))?;
    }
    if exists && command_type == COMMAND_UNINSTALL_TYPE && result_opt_stdout(result) {
        atunemanagedao::delete_atune_client_list(&client)
            .map_err(|err| AtuneError::database(format!("删除 atune 客户端失败: {}", err)))?;
    }
    Ok(())
}

pub fn result_opt_stdout(result: &CmdResult) -> bool {
    RESULT_OPT_MSG
        .iter()
        .any(|message| result.stdout.contains(message))
}

pub fn client_installed(uuid: &str) -> AtuneResult<bool> {
    atunemanagedao::is_exist(uuid)
}

pub fn installed_clients() -> AtuneResult<Vec<AtuneClient>> {
    atunemanagedao::list_clients()
}
