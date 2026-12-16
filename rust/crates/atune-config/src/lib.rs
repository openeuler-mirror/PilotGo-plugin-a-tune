//! config.yml 配置模型与加载器，对应 server/config/config.go。
//!
//! - `server` 定义与 yaml 字段一一对应的配置结构体。
//! - `loader` 负责读取 config.yml 并放入全局配置。
//! - `env` 支持用环境变量覆盖配置。
//! - `defaults` 在缺少配置时提供默认值。
//!
//! 全局配置使用 `once_cell` 的 `RwLock<Option<ServerConfig>>` 保存，
//! 与 Go 版本中 `config.Config()` 的单例语义保持一致。
pub mod defaults;
pub mod env;
pub mod loader;
pub mod server;

pub use loader::{config, init, read_config, set_config, try_config};
pub use server::{Etcd, HttpServer, LogOpts, MysqlDbInfo, PluginAtune, ServerConfig};
