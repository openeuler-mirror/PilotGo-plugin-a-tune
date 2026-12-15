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
