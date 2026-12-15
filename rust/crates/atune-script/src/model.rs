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

impl fmt::Display for ScriptKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// 一个模板脚本条目，字段与磁盘上的脚本一一对应。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptEntry {
    /// 所属调优对象，例如 tidb、spark、nginx。
    pub project: String,
    /// 脚本文件名，例如 prepare.sh。
    pub name: String,
    /// 脚本角色。
    pub kind: ScriptKind,
    /// 相对 server/template/template 的路径。
    pub path: String,
    /// 解释器，例如 /bin/sh 或 /usr/bin/bash。
    pub shebang: String,
    /// 脚本用途说明。
    pub summary: String,
    /// 脚本内最核心的一行命令，便于展示与复用。
    pub command: String,
}

impl ScriptEntry {
    /// 构造脚本条目。
    pub fn new(
        project: &str,
        name: &str,
        kind: ScriptKind,
        path: &str,
        shebang: &str,
        summary: &str,
        command: &str,
    ) -> Self {
        Self {
            project: project.to_string(),
            name: name.to_string(),
            kind,
            path: path.to_string(),
            shebang: shebang.to_string(),
            summary: summary.to_string(),
            command: command.to_string(),
        }
    }

    /// 是否为准备脚本。
    pub fn is_prepare(&self) -> bool {
        self.kind == ScriptKind::Prepare
    }

    /// 是否为压测脚本。
    pub fn is_benchmark(&self) -> bool {
        self.kind == ScriptKind::Benchmark
    }

    /// 拼接可读的相对路径。
    pub fn relative_path(&self) -> String {
        format!("{}/{}", self.project, self.name)
    }

    /// 返回可直接执行的命令，附带解释器。
    pub fn executable(&self) -> String {
        if self.shebang.is_empty() {
            format!("sh {}", self.path)
        } else {
            format!("{} {}", self.shebang, self.path)
        }
    }
}

/// systemd 单元描述，对应 server/scripts/PilotGo-plugin-a-tune.service。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceUnit {
    pub description: String,
    pub requires: String,
    pub after: String,
    pub service_type: String,
    pub restart: String,
    pub restart_sec: String,
    pub working_directory: String,
    pub exec_start: String,
}
