//! 单条命令执行结果，对应 model.RunResult。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RunResult {
    #[serde(default)]
    pub id: i32,
    #[serde(default)]
    pub task_id: i32,
    #[serde(default)]
