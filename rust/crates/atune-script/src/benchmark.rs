//! benchmark 脚本的封装与常见压测命令。
use crate::catalog::catalog_by_kind;
use crate::model::{ScriptEntry, ScriptKind};

/// 全部压测脚本。
pub fn benchmark_scripts() -> Vec<ScriptEntry> {
    catalog_by_kind(ScriptKind::Benchmark)
}

/// 某个调优对象的压测脚本。
pub fn benchmark_for(project: &str) -> Option<ScriptEntry> {
    benchmark_scripts().into_iter().find(|entry| entry.project == project)
}

/// 生成执行压测脚本的命令。
pub fn benchmark_command(project: &str) -> String {
    match benchmark_for(project) {
        Some(entry) => entry.executable(),
        None => format!("echo \"{} 没有 benchmark 脚本\"", project),
    }
}

