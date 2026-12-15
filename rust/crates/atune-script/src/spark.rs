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

/// 安装 HiBench。
pub fn install_hibench_command() -> String {
    command_for("spark", "install_hibench.sh", "sh install_hibench.sh")
}

/// 执行 HiBench 压测。
pub fn benchmark_command() -> String {
    command_for("spark", "spark_hibench.sh", "sh spark_hibench.sh")
}

/// 设置 spark 运行时环境变量。
pub fn run_env_command() -> String {
    command_for("spark", "run_env.sh", "source run_env.sh")
}

/// 修改 HiBench executor 数量的 sed 命令。
pub fn set_executor_num(num: u32) -> String {
    format!(
        "sed \"s/^hibench.yarn.executor.num.*/hibench.yarn.executor.num\\t{}/\" -i {}/conf/spark.conf",
        num, HIBENCH_HOME
    )
}

/// 修改 HiBench executor 核数的 sed 命令。
pub fn set_executor_core(core: u32) -> String {
    format!(
        "sed \"s/^hibench.yarn.executor.cores.*/hibench.yarn.executor.cores\\t{}/\" -i {}/conf/spark.conf",
        core, HIBENCH_HOME
    )
}

/// 修改 driver 内存的 sed 命令。
pub fn set_driver_memory(memory: &str) -> String {
    format!(
        "sed \"s/^hibench.driver.memory.*/hibench.driver.memory\\t{}/\" -i {}/conf/spark.conf",
        memory, HIBENCH_HOME
    )
}

/// 默认 spark 集群参数。
pub struct SparkProfile {
    pub num_executors: u32,
    pub executor_core: u32,
    pub executor_memory: String,
    pub driver_memory: String,
    pub default_parallelism: u32,
    pub sql_shuffle_partitions: u32,
}

impl Default for SparkProfile {
    fn default() -> Self {
        Self {
            num_executors: 3,
            executor_core: 3,
            executor_memory: "4g".to_string(),
            driver_memory: "2g".to_string(),
            default_parallelism: 50,
            sql_shuffle_partitions: 30,
        }
    }
}

fn command_for(project: &str, name: &str, fallback: &str) -> String {
    match find_script(project, name) {
        Some(entry) => entry.executable(),
        None => fallback.to_string(),
    }
}
