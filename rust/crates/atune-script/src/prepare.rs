//! prepare.sh 一类准备脚本的封装。
use crate::catalog::catalog_by_kind;
use crate::model::{ScriptEntry, ScriptKind};

/// 全部准备脚本。
pub fn prepare_scripts() -> Vec<ScriptEntry> {
    catalog_by_kind(ScriptKind::Prepare)
}

/// 某个调优对象的准备脚本。
pub fn prepare_for(project: &str) -> Option<ScriptEntry> {
    prepare_scripts().into_iter().find(|entry| entry.project == project)
}

/// 判断某个调优对象是否提供准备脚本。
pub fn has_prepare(project: &str) -> bool {
    prepare_for(project).is_some()
}

/// 生成执行准备脚本的命令；缺少路径时给出提示。
pub fn prepare_command(project: &str) -> String {
    match prepare_for(project) {
        Some(entry) => entry.executable(),
        None => format!("echo \"{} 没有 prepare.sh\"", project),
    }
}

/// 准备脚本通常会拷贝 server yaml 到 /etc/atuned/tuning/，这里给出统一前缀。
pub fn install_tuning_conf(project: &str) -> String {
    format!(
        "cp ./{}_server.yaml /etc/atuned/tuning/",
        project.replace('-', "_")
    )
}

/// 解压 enwik8 语料的命令，compress 与 compress_Except_example 共用。
pub fn unzip_enwik8(path: &str) -> String {
    format!("unzip {}/enwik8.zip", path)
}

/// 创建调优工作目录 /tmp/tune。
pub fn ensure_tune_dir() -> String {
    "mkdir -p /tmp/tune/".to_string()
}
