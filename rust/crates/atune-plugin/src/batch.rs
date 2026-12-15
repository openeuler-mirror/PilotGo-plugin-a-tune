//! 批量命令与命令执行结果，对应 SDK common.Batch / CmdResult。
use std::sync::Arc;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Batch {
    #[serde(default)]
    pub machine_uuids: Vec<String>,
}

