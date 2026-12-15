//! 对应 server/controller/atunemanage.go。
use axum::Json;

use atune_model::query::InstallForm;
use atune_plugin::{global_client, Batch};
use atune_service::atunemanageservice::atune_manage;
use atune_service::commands::{
    COMMAND_INSTALL_CMD, COMMAND_INSTALL_TYPE, COMMAND_UNINSTALL_CMD, COMMAND_UNINSTALL_TYPE,
};

use crate::response::{fail, param_error, success_empty, ApiJson};
