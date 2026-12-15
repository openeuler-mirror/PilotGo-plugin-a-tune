//! 调优任务与命令组，对应 model.Tasks / model.TaskCommand。
use serde::{Deserialize, Serialize};

use crate::tune::Tunes;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Tasks {
    #[serde(default)]
    pub id: i32,
    #[serde(default)]
    pub tune_id: i32,
    #[serde(default)]
    pub task_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub task_status: String,
    #[serde(default)]
    pub create_time: String,
    #[serde(default)]
    pub update_time: String,
    #[serde(default)]
    pub tune: Tunes,
    #[serde(default)]
    pub success_count: i32,
    #[serde(default)]
    pub uuid_count: i32,
}

impl Tasks {
    pub fn progress(&self) -> f64 {
        if self.uuid_count <= 0 {
            return 0.0;
        }
        (self.success_count as f64) * 100.0 / (self.uuid_count as f64)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TaskCommand {
    #[serde(default)]
    pub prepare_command: String,
    #[serde(default)]
    pub tune_command: String,
    #[serde(default)]
    pub restore_command: String,
}
