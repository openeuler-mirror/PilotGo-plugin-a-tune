//! a-tune 插件主程序，对应 server/main.go。
//!
//! 启动顺序与原 Go 版本一致：加载配置、初始化日志、初始化数据库、
//! 注册 etcd 服务、创建插件客户端、获取标签，最后启动 HTTP 服务并监听退出信号。
//!
//! - `cli` 解析命令行参数。
//! - `bootstrap` 完成各项初始化。
//! - `signal` 监听 SIGINT/SIGTERM/SIGQUIT。
//! - `shutdown` 处理注销与资源释放。
//! - `runtime` 编排整个启动与运行流程。
pub mod bootstrap;
pub mod cli;
pub mod runtime;
pub mod shutdown;
pub mod signal;

pub use cli::Cli;
pub use runtime::run;
