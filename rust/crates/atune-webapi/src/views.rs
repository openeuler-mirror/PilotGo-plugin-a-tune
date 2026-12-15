//! 对应 web/src/views 下的页面模型与交互状态。
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::types::{Atune, Task};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtuneListModel {
    pub tunes: Vec<Atune>,
    pub selected: Option<Atune>,
    pub dialog_visible: bool,
    pub dialog_type: String,
    pub title: String,
    pub width: String,
    pub is_update: bool,
}

impl Default for AtuneListModel {
    fn default() -> Self {
        Self {
            tunes: Vec::new(),
            selected: None,
            dialog_visible: false,
            dialog_type: "edit".to_string(),
            title: "调优模板信息".to_string(),
            width: "50%".to_string(),
            is_update: false,
        }
    }
}

impl AtuneListModel {
    pub fn open_create(&mut self) {
        self.dialog_visible = true;
        self.dialog_type = "edit".to_string();
        self.is_update = false;
    }

    pub fn open_detail(&mut self, row: Atune) {
        self.title = format!("{}详情", row.custom_name);
        self.selected = Some(row);
        self.dialog_visible = true;
        self.dialog_type = "detail".to_string();
        self.width = "70%".to_string();
    }

    pub fn close(&mut self) {
        self.dialog_visible = false;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskListModel {
    pub tasks: Vec<Task>,
    pub all_tune: Vec<String>,
    pub dialog_visible: bool,
}

impl Default for TaskListModel {
    fn default() -> Self {
        Self { tasks: Vec::new(), all_tune: Vec::new(), dialog_visible: false }
    }
}

impl TaskListModel {
    pub fn start_params(&self, row: &Task) -> Value {
        serde_json::json!({
            "machine_uuids": row.machine_uuids,
            "tuneId": row.tune_id,
            "taskId": row.id,
        })
    }

    pub fn filter_by_tune(&self, custom_name: &str) -> Vec<Task> {
        self.tasks
            .iter()
            .filter(|task| task.tune.custom_name == custom_name)
            .cloned()
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtuneDetailModel {
    pub tune: Atune,
    pub active: usize,
}

impl Default for AtuneDetailModel {
    fn default() -> Self {
        Self { tune: Atune::default(), active: 1 }
    }
}

impl AtuneDetailModel {
