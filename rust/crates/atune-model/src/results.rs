//! 任务结果聚合，对应 model.Results。
use serde::{Deserialize, Serialize};

use crate::run_result::RunResult;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Results {
    #[serde(rename = "taskId", default)]
    pub task_id: String,
    #[serde(rename = "machineUUID", default)]
    pub machine_uuid: String,
    #[serde(rename = "machineIp", default)]
    pub machine_ip: String,
    #[serde(rename = "cpuArch", default)]
    pub cpu_arch: String,
    #[serde(default)]
