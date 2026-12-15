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
