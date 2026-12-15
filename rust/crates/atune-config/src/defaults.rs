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
}

impl Default for Etcd {
    fn default() -> Self {
        Self {
            endpoints: vec!["127.0.0.1:2379".to_string()],
            service_name: "atune".to_string(),
            version: "v1".to_string(),
            menu_name: "A-Tune".to_string(),
            icon: "atune".to_string(),
            dial_timeout: 5,
        }
    }
}

impl Default for LogOpts {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            path: "./logs".to_string(),
            max_size: 10,
            max_backups: 5,
            max_age: 30,
            compress: true,
            stdout: true,
        }
    }
}

pub fn server_config() -> ServerConfig {
    ServerConfig::default()
}

pub fn mysql_database() -> String {
    MysqlDbInfo::default().database
}
