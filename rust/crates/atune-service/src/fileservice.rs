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
