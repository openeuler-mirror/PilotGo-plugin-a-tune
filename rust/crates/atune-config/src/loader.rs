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
