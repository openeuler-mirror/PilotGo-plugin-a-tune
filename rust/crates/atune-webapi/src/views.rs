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
    pub fn steps(&self) -> Vec<&'static str> {
        vec!["开始", "环境准备", "调优", "环境恢复"]
    }

    pub fn next(&mut self) {
        self.active += 1;
        if self.active > 3 {
            self.active = 1;
        }
    }

    pub fn current_shell(&self) -> &str {
        match self.active {
            2 => self.tune.prepare.as_str(),
            3 => self.tune.tune.as_str(),
            4 => self.tune.restore.as_str(),
            _ => "here is every step's shell script",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaskDetailModel {
    pub task: Task,
    pub uuids: Vec<Value>,
    pub drawer: bool,
    pub step_drawer: bool,
    pub current_uuid: String,
    pub step_command: String,
}

impl TaskDetailModel {
    pub fn refresh(&mut self, task: Task, uuids: Vec<Value>) {
        self.task = task;
        self.uuids = uuids;
    }

    pub fn open_compare(&mut self, uuid: &str) {
        self.current_uuid = uuid.to_string();
        self.drawer = true;
    }

    pub fn open_command(&mut self, command: String) {
        self.step_command = command;
        self.step_drawer = true;
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TuneResultModel {
    pub baseline: Value,
    pub final_evaluation: Value,
    pub final_optimization: Value,
    pub table_data: Vec<Value>,
}

impl TuneResultModel {
    pub fn apply(&mut self, payload: &Value) {
        self.baseline = payload.get("baseline_performance").cloned().unwrap_or(Value::Null);
        self.final_evaluation = payload.get("final_evaluation_value").cloned().unwrap_or(Value::Null);
        self.final_optimization = payload.get("final_optimization_result").cloned().unwrap_or(Value::Null);
        self.table_data = payload
            .get("tuning_result")
            .and_then(|value| value.as_array())
            .cloned()
            .unwrap_or_default();
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HomeModel {
    pub show_dialog: bool,
    pub show_detail: bool,
    pub selected: Option<Atune>,
}

impl HomeModel {
    pub fn update_route(&mut self, full_path: &str) {
        self.show_detail = full_path.contains("detail");
    }

    pub fn open_tune(&mut self, tune: Atune) {
        self.selected = Some(tune);
        self.show_dialog = true;
    }

    pub fn close(&mut self) {
        self.show_dialog = false;
    }
}
