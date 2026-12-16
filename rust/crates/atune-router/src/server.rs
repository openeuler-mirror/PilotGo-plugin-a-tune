//! HTTP 服务启动，对应 HttpServerInit。
use std::net::SocketAddr;

use atune_common::error::{AtuneError, AtuneResult};
use atune_config::server::HttpServer;

use crate::api::build_router;

pub fn parse_addr(addr: &str) -> AtuneResult<SocketAddr> {
    addr.parse::<SocketAddr>()
        .map_err(|err| AtuneError::config(format!("监听地址 {} 非法: {}", addr, err)))
