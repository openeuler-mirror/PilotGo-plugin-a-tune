//! 对应 web/src/types/atune.d.ts。
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Atune {
    #[serde(default)]
    pub id: i32,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub create_time: String,
    #[serde(default)]
    pub update_time: String,
    #[serde(rename = "tuneName", default)]
    pub tune_name: String,
    #[serde(default)]
    pub custom_name: String,
    #[serde(rename = "workDir", default)]
    pub work_dir: String,
    #[serde(default)]
    pub prepare: String,
    #[serde(default)]
    pub tune: String,
    #[serde(default)]
    pub restore: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Task {
    #[serde(default)]
    pub id: i32,
    #[serde(default)]
    pub uuid_count: i32,
    #[serde(default)]
    pub success_count: i32,
    #[serde(default)]
    pub task_name: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub task_status: String,
    #[serde(default)]
    pub create_time: String,
    #[serde(default)]
    pub update_time: String,
    #[serde(default)]
    pub results: Vec<Value>,
    #[serde(default)]
    pub tune_id: i32,
    #[serde(default)]
    pub tune: Atune,
    #[serde(default)]
    pub machine_uuids: Vec<String>,
    #[serde(default)]
    pub description: String,
}

impl Task {
    pub fn progress(&self) -> i32 {
        if self.uuid_count <= 0 {
            return 0;
        }
        (self.success_count * 100) / self.uuid_count
    }

    pub fn is_running(&self) -> bool {
        self.task_status == "运行中"
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RectConfig {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub fill: String,
    pub stroke: String,
    pub shadow_blur: f64,
    pub corner_radius: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Result {
    pub code: i32,
    #[serde(default)]
    pub msg: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResultData {
    #[serde(flatten)]
    pub base: Result,
    #[serde(default)]
    pub data: Vec<Value>,
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub page: usize,
    #[serde(default)]
    pub size: usize,
    #[serde(default)]
    pub total: i64,
}

impl ResultData {
    pub fn is_ok(&self) -> bool {
        self.base.code == 200
    }
}

pub type TaskArray = Vec<Task>;
pub type AtuneArray = Vec<Atune>;
