//! 配置加载器：读取 ./config.yml 并放入全局，对应 config.Init/Config。
use std::fs;
use std::sync::RwLock;

use once_cell::sync::Lazy;

use atune_common::error::{AtuneError, AtuneResult};

use crate::server::ServerConfig;

pub const CONFIG_FILE: &str = "./config.yml";

static GLOBAL_CONFIG: Lazy<RwLock<Option<ServerConfig>>> = Lazy::new(|| RwLock::new(None));

pub fn init() -> AtuneResult<()> {
    let cfg = read_config(CONFIG_FILE)?;
    set_config(cfg);
    Ok(())
}

pub fn init_from_str(content: &str) -> AtuneResult<()> {
    let cfg: ServerConfig = serde_yaml::from_str(content)
        .map_err(|err| AtuneError::config(format!("yaml 解析失败: {}", err)))?;
    set_config(cfg);
    Ok(())
}

pub fn read_config(path: &str) -> AtuneResult<ServerConfig> {
    let content = fs::read_to_string(path)
        .map_err(|err| AtuneError::config(format!("打开 {} 失败: {}", path, err)))?;
    let cfg: ServerConfig = serde_yaml::from_str(&content)
        .map_err(|err| AtuneError::config(format!("yaml 解析失败: {}", err)))?;
    Ok(crate::env::apply_env(cfg))
}

pub fn set_config(cfg: ServerConfig) {
    let mut guard = GLOBAL_CONFIG.write().unwrap_or_else(|e| e.into_inner());
    *guard = Some(cfg);
}

pub fn config() -> ServerConfig {
    try_config().unwrap_or_else(crate::defaults::server_config)
}

pub fn try_config() -> Option<ServerConfig> {
    let guard = GLOBAL_CONFIG.read().unwrap_or_else(|e| e.into_inner());
    guard.clone()
}

pub fn reset() {
    let mut guard = GLOBAL_CONFIG.write().unwrap_or_else(|e| e.into_inner());
    *guard = None;
}
