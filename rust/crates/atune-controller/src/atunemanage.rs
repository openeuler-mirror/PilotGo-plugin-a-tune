//! 对应 server/controller/atunemanage.go。
use axum::Json;

use atune_model::query::InstallForm;
use atune_plugin::{global_client, Batch};
use atune_service::atunemanageservice::atune_manage;
use atune_service::commands::{
    COMMAND_INSTALL_CMD, COMMAND_INSTALL_TYPE, COMMAND_UNINSTALL_CMD, COMMAND_UNINSTALL_TYPE,
};

use crate::response::{fail, param_error, success_empty, ApiJson};

pub async fn atune_client_install(Json(form): Json<InstallForm>) -> ApiJson {
    if form.uuids.is_empty() {
        return param_error();
    }
    handle_batch(form.uuids, COMMAND_INSTALL_CMD, COMMAND_INSTALL_TYPE).await
}

pub async fn atune_client_remove(Json(form): Json<InstallForm>) -> ApiJson {
    if form.uuids.is_empty() {
        return param_error();
    }
    handle_batch(form.uuids, COMMAND_UNINSTALL_CMD, COMMAND_UNINSTALL_TYPE).await
}

async fn handle_batch(uuids: Vec<String>, command: &str, command_type: &str) -> ApiJson {
    let client = match global_client() {
        Some(client) => client,
        None => return fail("插件客户端尚未初始化"),
    };
    let batch = Batch { machine_uuids: uuids };
    match client.run_command(&batch, command).await {
        Ok(results) => {
            for result in &results {
                if let Err(err) = atune_manage(result, command_type) {
                    atune_common::logger::error(&format!("处理结果失败: {}", err));
                }
            }
            success_empty("指令下发完成")
        }
        Err(err) => fail(&err.to_string()),
    }
}
