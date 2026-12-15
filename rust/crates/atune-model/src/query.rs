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
    pub task_name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeleteIds {
    #[serde(default)]
    pub ids: Vec<i32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaskIdQuery {
    #[serde(rename = "taskId", default)]
    pub task_id: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TuneResultQuery {
    #[serde(rename = "taskId", default)]
    pub task_id: String,
    #[serde(default)]
    pub uuid: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NameQuery {
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchParams {
    #[serde(default)]
    pub search: String,
    #[serde(default)]
    pub page: usize,
    #[serde(rename = "pageSize", alias = "size", default)]
    pub page_size: usize,
}

impl SearchParams {
    pub fn keyword(&self) -> &str {
        self.search.as_str()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TuneForm(pub Tunes);
