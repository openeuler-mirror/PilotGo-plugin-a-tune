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
