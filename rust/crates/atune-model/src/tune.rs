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
