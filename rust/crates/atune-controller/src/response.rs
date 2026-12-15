//! 统一响应封装，等价于 Go 版 response.Success / Fail / DataPagination。
use axum::Json;
use serde::Serialize;
use serde_json::Value;

use atune_common::error::AtuneError;
use atune_common::pagination::PaginationQ;
use atune_common::result::ApiResponse;

pub type ApiJson = Json<ApiResponse<Value>>;

pub fn to_value<T: Serialize>(data: T) -> Value {
    serde_json::to_value(data).unwrap_or(Value::Null)
}

pub fn success<T: Serialize>(data: T, msg: &str) -> ApiJson {
    Json(ApiResponse {
        code: 200,
        data: Some(to_value(data)),
        msg: msg.to_string(),
        ok: true,
        page: 1,
        size: 0,
        total: 0,
    })
}

pub fn success_empty(msg: &str) -> ApiJson {
    Json(ApiResponse {
        code: 200,
        data: None,
        msg: msg.to_string(),
        ok: true,
        page: 1,
        size: 0,
        total: 0,
    })
}

pub fn fail(msg: &str) -> ApiJson {
    Json(ApiResponse::<Value>::fail(msg))
}

pub fn fail_error(err: &AtuneError) -> ApiJson {
    fail(&err.to_string())
}

pub fn paginated<T: Serialize>(data: T, total: i64, query: &PaginationQ, msg: &str) -> ApiJson {
    Json(ApiResponse {
        code: 200,
        data: Some(to_value(data)),
        msg: msg.to_string(),
        ok: true,
        page: query.page,
        size: query.page_size,
        total,
    })
}

pub fn param_error() -> ApiJson {
    fail("parameter error")
}
