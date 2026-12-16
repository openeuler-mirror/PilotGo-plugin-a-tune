//! 路由与 HTTP 服务，对应 server/router/router.go。
//!
//! - `api` 负责组装 axum Router 并挂载全部业务路由。
//! - `routes` 定义 plugin 接口与静态资源的分组。
//! - `middleware` 提供请求日志与鉴权中间件。
//! - `static_files` 负责前端构建产物与模板下载。
//! - `server` 完成监听地址解析与 axum Server 启动。
pub mod api;
pub mod middleware;
pub mod routes;
pub mod server;
pub mod static_files;

pub use api::build_router;
pub use server::{http_server_init, parse_addr};
