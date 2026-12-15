//! 默认配置值，便于在没有 config.yml 时给出可诊断的默认参数。
use crate::server::{Etcd, HttpServer, LogOpts, MysqlDbInfo, PluginAtune, ServerConfig};

impl Default for PluginAtune {
    fn default() -> Self {
        Self { url: String::new() }
    }
}

impl Default for HttpServer {
    fn default() -> Self {
        Self { addr: "127.0.0.1:8099".to_string() }
    }
}

impl Default for MysqlDbInfo {
    fn default() -> Self {
        Self {
            host_name: "127.0.0.1".to_string(),
            port: 3306,
            user: "root".to_string(),
            password: String::new(),
            database: "atune".to_string(),
        }
    }
