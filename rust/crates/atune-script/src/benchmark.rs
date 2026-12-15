//! benchmark 脚本的封装与常见压测命令。
use crate::catalog::catalog_by_kind;
use crate::model::{ScriptEntry, ScriptKind};

/// 全部压测脚本。
pub fn benchmark_scripts() -> Vec<ScriptEntry> {
    catalog_by_kind(ScriptKind::Benchmark)
}

/// 某个调优对象的压测脚本。
pub fn benchmark_for(project: &str) -> Option<ScriptEntry> {
