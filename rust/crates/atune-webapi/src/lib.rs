//! 前端 web/src 的 Rust 等价实现：API 描述、Pinia Store、Router 与组件模型。
//!
//! 模块与前端源码的对应关系：
//! - `atune_api` / `result_api` / `request` 对应 web/src/api 下的请求封装。
//! - `store_atune` / `store_router` 对应 web/src/store 下的 Pinia store。
//! - `router_view` / `views` / `components` 对应 router、views 与 components 目录。
//! - `types` 对应 web/src/types/atune.d.ts 中的类型定义。
//! - `vite` 对应 web/vite.config.ts 的构建配置。
pub mod app;
pub mod atune_api;
pub mod components;
pub mod errors;
