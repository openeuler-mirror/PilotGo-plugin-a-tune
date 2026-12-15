//! 单条命令执行结果，对应 model.RunResult。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RunResult {
    #[serde(default)]
    pub id: i32,
    #[serde(default)]
    pub task_id: i32,
    #[serde(default)]
    pub machine_uuid: String,
    #[serde(default)]
    pub command_type: String,
    #[serde(rename = "startTime", default)]
    pub start_time: String,
    #[serde(rename = "endTime", default)]
    pub end_time: String,
    #[serde(default)]
    pub retcode: i32,
    #[serde(default)]
    pub stdout: String,
    #[serde(default)]
    pub is_success: String,
}

impl RunResult {
    pub fn waiting(task_id: i32, uuid: &str, command_type: &str) -> Self {
        Self {
            task_id,
            machine_uuid: uuid.to_string(),
            command_type: command_type.to_string(),
            is_success: "waiting".to_string(),
            ..Self::default()
        }
    }

    pub fn is_failed(&self) -> bool {
        self.is_success == "fail"
    }
}
