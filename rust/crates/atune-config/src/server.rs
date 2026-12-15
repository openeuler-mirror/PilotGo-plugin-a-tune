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
