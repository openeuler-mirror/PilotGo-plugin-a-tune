//! 配置加载器：读取 ./config.yml 并放入全局，对应 config.Init/Config。
use std::fs;
use std::sync::RwLock;

use once_cell::sync::Lazy;

use atune_common::error::{AtuneError, AtuneResult};

use crate::server::ServerConfig;

pub const CONFIG_FILE: &str = "./config.yml";
