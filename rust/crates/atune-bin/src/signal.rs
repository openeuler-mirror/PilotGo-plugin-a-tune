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
