//! 调优模板，对应 model.Tunes。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Tunes {
    #[serde(default)]
    pub id: i32,
    #[serde(rename = "tuneName", default)]
    pub tune_name: String,
    #[serde(default)]
    pub custom_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub create_time: String,
    #[serde(default)]
    pub update_time: String,
    #[serde(rename = "workDir", default)]
    pub work_directory: String,
    #[serde(default)]
    pub prepare: String,
    #[serde(default)]
    pub tune: String,
    #[serde(default)]
    pub restore: String,
    #[serde(rename = "note", default)]
    pub notes: String,
}

impl Tunes {
    pub fn task_command(&self) -> String {
        format!("{} && {}", self.work_directory, self.prepare)
    }

    pub fn is_valid(&self) -> bool {
        !self.tune_name.trim().is_empty()
    }
}
