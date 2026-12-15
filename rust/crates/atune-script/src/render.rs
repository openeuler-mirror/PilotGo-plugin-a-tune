//! 脚本占位符渲染。
//!
//! 原模板中的脚本常带有 `{tables}`、`{table_size}` 或
//! `will be replaced after running prepare.sh` 这样的占位内容，
//! 这里提供统一的替换逻辑。
use std::collections::BTreeMap;

/// 渲染变量表。
pub type RenderVars = BTreeMap<String, String>;

/// 渲染 `{key}` 形式的占位符，未命中的占位符保持原样。
pub fn render(template: &str, vars: &RenderVars) -> String {
    let mut out = template.to_string();
    for (key, value) in vars {
        out = out.replace(&format!("{{{}}}", key), value);
        out = out.replace(&format!("<{}>", key), value);
    }
    out
}

/// prepare.sh 运行时动态替换的固定占位串。
pub const PREPARE_PLACEHOLDER: &str = "will be replaced after running prepare.sh";

/// 把 prepare 阶段生成的路径回填到脚本中。
pub fn apply_prepare_replacements(script: &str, work_dir: &str) -> String {
    script.replace(PREPARE_PLACEHOLDER, work_dir)
}

/// mysql_sysbench 脚本使用的默认变量。
pub fn sysbench_vars(tables: u32, table_size: u32) -> RenderVars {
    let mut vars = RenderVars::new();
    vars.insert("tables".to_string(), tables.to_string());
    vars.insert("table_size".to_string(), table_size.to_string());
    vars
}

/// 拼接 ssh 远程执行命令，处理密钥与无密钥两种情况。
pub fn ssh_command(host: &str, key: Option<&str>, command: &str) -> String {
    match key {
        Some(key) => format!("ssh -i {} root@{} -t \"{}\"", key, host, command),
        None => format!("ssh root@{} -t \"{}\"", host, command),
    }
}

/// 拼接 scp 回传结果文件的命令。
pub fn scp_command(host: &str, key: Option<&str>, remote: &str, local: &str) -> String {
    match key {
        Some(key) => format!("scp -i {} root@{}:{} {}", key, host, remote, local),
        None => format!("scp root@{}:{} {}", host, remote, local),
    }
}
