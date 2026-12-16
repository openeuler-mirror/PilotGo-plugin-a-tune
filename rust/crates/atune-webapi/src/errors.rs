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

pub type WebApiResult<T> = Result<T, WebApiError>;

impl WebApiError {
    /// 构造参数校验错误。
    pub fn invalid(msg: impl Into<String>) -> Self {
        WebApiError::Invalid(msg.into())
    }

    /// 判断是否为接口地址缺失。
    pub fn is_empty_url(&self) -> bool {
        matches!(self, WebApiError::EmptyUrl)
    }
}
