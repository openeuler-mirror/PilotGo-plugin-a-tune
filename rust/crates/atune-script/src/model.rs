//! 脚本与 systemd 单元的数据模型。
use std::fmt;

/// 脚本在调优流程中的角色，对应 prepare / benchmark / 管理类脚本。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptKind {
    /// prepare.sh 一类的环境准备脚本。
    Prepare,
    /// *_benchmark.sh 或 *-test.sh 一类的压测脚本。
    Benchmark,
    /// 安装依赖的脚本，例如 install-tidb.sh。
    Install,
    /// 启动、停止等管理脚本。
    Manage,
    /// 生成配置文件或写入内核参数的脚本。
    Config,
}

impl ScriptKind {
    /// 返回脚本角色的大写标签。
    pub fn label(&self) -> &'static str {
        match self {
            ScriptKind::Prepare => "PREPARE",
            ScriptKind::Benchmark => "BENCHMARK",
            ScriptKind::Install => "INSTALL",
            ScriptKind::Manage => "MANAGE",
            ScriptKind::Config => "CONFIG",
        }
    }
}
