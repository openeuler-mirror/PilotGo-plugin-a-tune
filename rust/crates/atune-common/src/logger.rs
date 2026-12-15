//! 日志初始化与便捷函数，对应 PilotGo SDK logger。
use tracing_subscriber::EnvFilter;

pub fn init(level: &str) -> Result<(), String> {
    let filter = EnvFilter::new(if level.is_empty() { "info" } else { level });
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init()
        .map_err(|err| err.to_string())
}
