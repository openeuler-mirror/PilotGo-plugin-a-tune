//! 服务配置结构体，字段名保持与 config.yml 的 yaml tag 一致。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginAtune {
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HttpServer {
    pub addr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MysqlDbInfo {
    #[serde(rename = "host")]
    pub host_name: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub database: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Etcd {
    pub endpoints: Vec<String>,
    pub service_name: String,
    pub version: String,
    pub menu_name: String,
    pub icon: String,
    pub dial_timeout: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LogOpts {
    pub level: String,
    pub path: String,
    pub max_size: u64,
    pub max_backups: i32,
    pub max_age: i32,
    pub compress: bool,
    pub stdout: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ServerConfig {
    pub plugin_atune: PluginAtune,
    pub http_server: HttpServer,
    pub log: LogOpts,
    pub mysql: MysqlDbInfo,
    pub etcd: Etcd,
}

impl ServerConfig {
    pub fn http_addr(&self) -> String {
        self.http_server.addr.clone()
    }

    pub fn log_level(&self) -> String {
        self.log.level.clone()
    }

    pub fn service_name(&self) -> String {
        self.etcd.service_name.clone()
    }

    pub fn mysql_dsn(&self) -> String {
        format!(
            "{}:{}@({}:{})/{}?charset=utf8mb4&parseTime=true",
            self.mysql.user, self.mysql.password, self.mysql.host_name,
            self.mysql.port, self.mysql.database
        )
    }
}
