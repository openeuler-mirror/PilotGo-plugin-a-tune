//! 环境变量覆盖，便于容器化部署时不需要改写 config.yml。
use std::env;

use crate::server::ServerConfig;

pub fn apply_env(mut cfg: ServerConfig) -> ServerConfig {
    if let Ok(value) = env::var("ATUNE_HTTP_ADDR") {
        cfg.http_server.addr = value;
    }
    if let Ok(value) = env::var("ATUNE_MYSQL_HOST") {
        cfg.mysql.host_name = value;
    }
    if let Ok(value) = env::var("ATUNE_MYSQL_PORT") {
        if let Ok(port) = value.parse::<u16>() {
            cfg.mysql.port = port;
        }
    }
    if let Ok(value) = env::var("ATUNE_MYSQL_USER") {
        cfg.mysql.user = value;
    }
    if let Ok(value) = env::var("ATUNE_MYSQL_PASSWORD") {
        cfg.mysql.password = value;
    }
    if let Ok(value) = env::var("ATUNE_MYSQL_DATABASE") {
        cfg.mysql.database = value;
    }
    if let Ok(value) = env::var("ATUNE_LOG_LEVEL") {
        cfg.log.level = value;
    }
    cfg
}
