//! 前端 API 层错误。
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WebApiError {
    #[error("接口地址为空")]
    EmptyUrl,
    #[error("字段校验失败: {0}")]
    Invalid(String),
    #[error("序列化失败: {0}")]
    Serde(#[from] serde_json::Error),
}

