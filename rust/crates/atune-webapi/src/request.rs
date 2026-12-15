//! 对应 web/src/api/request.ts：axios 实例、请求头与响应拦截。
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HttpMethod {
    Get,
    Post,
    Delete,
}

impl HttpMethod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Get => "get",
            Self::Post => "post",
            Self::Delete => "delete",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestSpec {
    pub url: String,
    pub method: HttpMethod,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl RequestSpec {
    pub fn new(url: &str, method: HttpMethod) -> Self {
        Self { url: url.to_string(), method, params: None, data: None }
    }

    pub fn get(url: &str, params: Option<Value>) -> Self {
        Self { url: url.to_string(), method: HttpMethod::Get, params, data: None }
    }

    pub fn post(url: &str, data: Option<Value>) -> Self {
        Self { url: url.to_string(), method: HttpMethod::Post, params: None, data }
    }

    pub fn delete(url: &str, data: Option<Value>) -> Self {
        Self { url: url.to_string(), method: HttpMethod::Delete, params: None, data }
    }

    pub fn is_write(&self) -> bool {
        !matches!(self.method, HttpMethod::Get)
    }
}

#[derive(Debug, Clone)]
