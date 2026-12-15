//! 退出信号监听，对应 main.go 中的 signal.Notify(SIGINT, SIGTERM, SIGQUIT)。
use tokio::signal::unix::{signal, SignalKind};

use atune_common::error::{AtuneError, AtuneResult};

/// 支持的退出信号。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutdownSignal {
    Interrupt,
    Terminate,
    Quit,
}

impl ShutdownSignal {
    /// 信号名称，用于日志输出。
    pub fn name(&self) -> &'static str {
        match self {
            ShutdownSignal::Interrupt => "SIGINT",
            ShutdownSignal::Terminate => "SIGTERM",
            ShutdownSignal::Quit => "SIGQUIT",
        }
    }
}

/// 等待任意一个退出信号。
pub async fn wait_for_shutdown() -> AtuneResult<ShutdownSignal> {
    let mut interrupt = signal(SignalKind::interrupt())
        .map_err(|err| AtuneError::remote(format!("监听 SIGINT 失败: {}", err)))?;
    let mut terminate = signal(SignalKind::terminate())
        .map_err(|err| AtuneError::remote(format!("监听 SIGTERM 失败: {}", err)))?;
    let mut quit = signal(SignalKind::quit())
        .map_err(|err| AtuneError::remote(format!("监听 SIGQUIT 失败: {}", err)))?;

    tokio::select! {
        _ = interrupt.recv() => Ok(ShutdownSignal::Interrupt),
        _ = terminate.recv() => Ok(ShutdownSignal::Terminate),
        _ = quit.recv() => Ok(ShutdownSignal::Quit),
    }
}

/// 描述某个信号的处理结果。
pub fn describe(signal: ShutdownSignal) -> String {
    format!("signal interrupted: {}", signal.name())
}
