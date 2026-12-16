//! HTTP 服务启动，对应 HttpServerInit。
use std::net::SocketAddr;

use atune_common::error::{AtuneError, AtuneResult};
use atune_config::server::HttpServer;

use crate::api::build_router;

pub fn parse_addr(addr: &str) -> AtuneResult<SocketAddr> {
    addr.parse::<SocketAddr>()
        .map_err(|err| AtuneError::config(format!("监听地址 {} 非法: {}", addr, err)))
}

pub async fn http_server_init(conf: &HttpServer) -> AtuneResult<()> {
    let addr = parse_addr(&conf.addr)?;
    atune_common::logger::info(&format!("start http service on: http://{}", addr));
    axum::Server::bind(&addr)
        .serve(build_router().into_make_service())
        .await
        .map_err(|err| AtuneError::remote(format!("http server 退出: {}", err)))
}

pub async fn serve_with(addr: SocketAddr) -> AtuneResult<()> {
    axum::Server::bind(&addr)
        .serve(build_router().into_make_service())
        .await
        .map_err(|err| AtuneError::remote(err.to_string()))
}

pub fn describe(conf: &HttpServer) -> String {
    format!("http://{}", conf.addr)
}
