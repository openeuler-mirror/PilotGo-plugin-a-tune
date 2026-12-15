//! prepare.sh 一类准备脚本的封装。
use crate::catalog::catalog_by_kind;
use crate::model::{ScriptEntry, ScriptKind};

/// 全部准备脚本。
pub fn prepare_scripts() -> Vec<ScriptEntry> {
    catalog_by_kind(ScriptKind::Prepare)
}

/// 某个调优对象的准备脚本。
pub fn prepare_for(project: &str) -> Option<ScriptEntry> {
