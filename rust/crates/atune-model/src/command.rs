//! 命令类型与执行状态常量，与 Go service/resultservice.go 保持一致。
use serde::{Deserialize, Serialize};

pub const COMMAND_TYPE_PREPARE: &str = "环境准备";
pub const COMMAND_TYPE_TUNE: &str = "调优";
pub const COMMAND_TYPE_RESTORE: &str = "环境恢复";

pub const IS_SUCCESS_WAITING: &str = "waiting";
pub const IS_SUCCESS_RUNNING: &str = "running";
pub const IS_SUCCESS_FAIL: &str = "fail";
pub const IS_SUCCESS_SUCCESS: &str = "success";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandType {
    Prepare,
    Tune,
    Restore,
}

impl CommandType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Prepare => COMMAND_TYPE_PREPARE,
            Self::Tune => COMMAND_TYPE_TUNE,
            Self::Restore => COMMAND_TYPE_RESTORE,
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            COMMAND_TYPE_PREPARE => Some(Self::Prepare),
            COMMAND_TYPE_TUNE => Some(Self::Tune),
            COMMAND_TYPE_RESTORE => Some(Self::Restore),
            _ => None,
        }
    }
}
