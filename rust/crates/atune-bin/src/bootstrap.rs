//! 启动阶段的各项初始化，逐一对应 main.go 中的调用。
use atune_common::error::{AtuneError, AtuneResult};
use atune_config::server::ServerConfig;
use atune_config::{defaults, env, loader};
use atune_plugin::client::{set_global_client, PluginClient};
use atune_plugin::registry::{RegistryOptions, ServiceRegistrar};
use atune_service::{get_extentions, get_permissions, get_tags};

/// 加载配置文件并写入全局配置。
pub fn init_config(path: &str) -> AtuneResult<ServerConfig> {
    let cfg = if path.is_empty() {
        loader::init()?;
        loader::config()
