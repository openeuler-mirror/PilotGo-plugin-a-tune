//! 关闭阶段的处理，对应 main.go 中 EXIT 标签后的逻辑。
use atune_common::logger;
use atune_plugin::registry::ServiceRegistrar;

use crate::signal::ShutdownSignal;

/// 记录退出信号并打印告别日志。
pub fn report(signal: ShutdownSignal) {
    logger::info(&format!("signal interrupted: {}", signal.name()));
    logger::info("exit system, bye~");
}

/// 注销已注册的服务。
pub fn deregister(registrar: Option<&ServiceRegistrar>) {
    if let Some(registrar) = registrar {
        if let Err(err) = registrar.deregister() {
            logger::error(&format!("deregister failed: {}", err));
        }
    }
}

/// 关闭数据库连接。
pub fn close_db() {
    atune_db::reset();
}

/// 完整的关闭流程。
pub fn shutdown(registrar: Option<&ServiceRegistrar>, signal: ShutdownSignal) {
    report(signal);
    deregister(registrar);
    close_db();
}

/// 未知信号时的提示。
pub fn unknown(signal: ShutdownSignal) {
    logger::info(&format!("unknown signal: {}", signal.name()));
}
