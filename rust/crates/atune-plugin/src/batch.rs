//! 批量命令与命令执行结果，对应 SDK common.Batch / CmdResult。
use std::sync::Arc;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Batch {
    #[serde(default)]
    pub machine_uuids: Vec<String>,
}

impl Batch {
    pub fn one(uuid: &str) -> Self {
        Self { machine_uuids: vec![uuid.to_string()] }
    }

    pub fn len(&self) -> usize {
        self.machine_uuids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.machine_uuids.is_empty()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CmdResult {
    #[serde(rename = "machineUUID", default)]
    pub machine_uuid: String,
    #[serde(default)]
    pub retcode: i32,
    #[serde(default)]
    pub stdout: String,
    #[serde(default)]
    pub stderr: String,
}

impl CmdResult {
    pub fn success(uuid: &str, stdout: String) -> Self {
        Self { machine_uuid: uuid.to_string(), retcode: 0, stdout, stderr: String::new() }
    }

    pub fn failed(uuid: &str, stderr: String) -> Self {
        Self { machine_uuid: uuid.to_string(), retcode: -1, stdout: String::new(), stderr }
    }

    pub fn output(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
}

pub type ResultCallback = Arc<dyn Fn(&[CmdResult]) + Send + Sync + 'static>;
