//! 模板脚本与 systemd 单元的数据化实现，对应 server/scripts 与 server/template 下的 .sh。
//!
//! 原仓库中这些脚本都以静态文件形式随模板下发，这里把它们建模为可枚举的数据，
//! 并提供占位符渲染与命令拼装逻辑，便于迁移到 Rust 侧统一管理。
pub mod benchmark;
pub mod catalog;
pub mod hive;
pub mod model;
pub mod prepare;
pub mod render;
pub mod service;
