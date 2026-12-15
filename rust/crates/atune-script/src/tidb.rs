//! tidb 集群相关脚本的命令拼装，对应 tidb 目录下 9 个 .sh。
use crate::catalog::{find_script, ScriptKind};

/// 启动 tidb 集群。
pub fn start_command() -> String {
    script_or("tidb", "start_tidb.sh", "sh start_tidb.sh")
}

/// 停止 tidb 集群。
pub fn stop_command() -> String {
    script_or("tidb", "stop_tidb.sh", "sh stop_tidb.sh")
}

/// 生成 tikv 配置文件。
pub fn config_command() -> String {
    script_or("tidb", "config.sh", "sh config.sh")
}

/// 准备 sysbench 数据。
pub fn prepare_data_command() -> String {
    script_or("tidb", "prepare_data.sh", "sh prepare_data.sh")
}

/// 一键部署并压测。
pub fn auto_run_command() -> String {
    script_or("tidb", "auto_run.sh", "sh auto_run.sh")
}

/// 安装 tidb 组件。
pub fn install_tidb_command() -> String {
    script_or("tidb", "install-tidb.sh", "sh install-tidb.sh")
}

/// 安装 sysbench。
pub fn install_sysbench_command() -> String {
    script_or("tidb", "install-sysbench.sh", "sh install-sysbench.sh")
}

/// 生成 source_data.ini 中的一行 key=value。
pub fn source_data_line(key: &str, value: &str) -> String {
    format!("{}={}", key, value)
}

/// tidb.sh 默认写入的 tikv 参数，保持与原脚本一致。
pub fn default_tikv_params() -> Vec<(&'static str, &'static str)> {
    vec![
        ("server__grpc_concurrency", "5"),
        ("server__scheduler_worker_pool_size", "4"),
        ("storage_block_cache__capacity", "1"),
        ("raftstore__region_max_size", "256"),
    ]
}

/// 把默认参数渲染为 source_data.ini 的行集合。
pub fn source_data_lines() -> Vec<String> {
    default_tikv_params()
        .into_iter()
        .map(|(key, value)| source_data_line(key, value))
        .collect()
}

fn script_or(project: &str, name: &str, fallback: &str) -> String {
    match find_script(project, name) {
        Some(entry) if entry.kind != ScriptKind::Benchmark => entry.executable(),
        _ => fallback.to_string(),
    }
}
