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

