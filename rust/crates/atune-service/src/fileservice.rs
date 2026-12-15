//! 对应 server/service/fileservice.go，负责把调优模板 tar 包上传到主程序。
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use atune_common::error::{AtuneError, AtuneResult};
use atune_config::loader::config;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    #[serde(rename = "code", default)]
    pub status_code: i32,
    #[serde(default)]
    pub data: Option<Value>,
    #[serde(rename = "msg", default)]
    pub message: String,
}

impl Response {
    pub fn ok(message: &str) -> Self {
        Self { status_code: 200, data: None, message: message.to_string() }
    }

    pub fn is_success(&self) -> bool {
        self.status_code == 200
    }
