//! spark 自动部署与 HiBench 压测脚本，对应 spark 目录下 6 个 .sh。
use crate::catalog::find_script;

/// spark 默认安装目录。
pub const SPARK_HOME: &str = "/opt/spark";

/// HiBench 默认安装目录。
pub const HIBENCH_HOME: &str = "/apps/HiBench";

/// 安装 spark。
pub fn install_spark_command() -> String {
    command_for("spark", "install_spark.sh", "sh install_spark.sh")
}

