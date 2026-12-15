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
    pub page: usize,
    pub size: usize,
    pub total: i64,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T, msg: impl Into<String>) -> Self {
        Self {
            code: 200,
            data: Some(data),
            msg: msg.into(),
            ok: true,
            page: 1,
            size: 0,
            total: 0,
        }
    }

    pub fn fail(msg: impl Into<String>) -> Self {
        Self {
            code: 500,
            data: None,
            msg: msg.into(),
            ok: false,
            page: 1,
            size: 0,
            total: 0,
        }
    }

    pub fn paginated(data: T, total: i64, query: &PaginationQ) -> Self {
        Self {
            code: 200,
            data: Some(data),
            msg: "查询成功".to_string(),
            ok: true,
            page: query.page,
            size: query.page_size,
            total,
        }
    }

    pub fn with_msg(mut self, msg: impl Into<String>) -> Self {
        self.msg = msg.into();
        self
    }
}
