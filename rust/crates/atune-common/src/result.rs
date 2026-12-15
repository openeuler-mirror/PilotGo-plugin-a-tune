//! 统一 API 响应结构，字段与前端 types/atune.d.ts 对齐。
use serde::{Deserialize, Serialize};

use crate::pagination::PaginationQ;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub code: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    pub msg: String,
    pub ok: bool,
