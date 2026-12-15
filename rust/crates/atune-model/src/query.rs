//! 请求体模型，对应 controller 中匿名结构体与前端表单。
use serde::{Deserialize, Serialize};

use crate::tune::Tunes;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstallForm {
    #[serde(default)]
    pub uuids: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StartTaskForm {
    #[serde(rename = "tuneId", default)]
    pub tune_id: i32,
    #[serde(rename = "taskId", default)]
    pub task_id: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreateTaskForm {
    #[serde(default)]
    pub machine_uuids: Vec<String>,
    #[serde(default)]
    pub tune_id: i32,
    #[serde(default)]
