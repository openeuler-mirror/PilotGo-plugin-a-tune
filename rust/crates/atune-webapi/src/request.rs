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
pub struct RequestClient {
    pub base_url: String,
    pub timeout: u64,
    pub headers: HashMap<String, String>,
}

impl Default for RequestClient {
    fn default() -> Self {
        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_string(), "application/json".to_string());
        headers.insert("token".to_string(), String::new());
        headers.insert("X-Requested-With".to_string(), "XMLHttpRequest".to_string());
        Self { base_url: String::new(), timeout: 5000, headers }
    }
}

impl RequestClient {
    pub fn new(base_url: &str) -> Self {
        Self { base_url: base_url.to_string(), ..Self::default() }
    }

    pub fn build(&self, spec: &RequestSpec) -> RequestSpec {
        RequestSpec {
            url: format!("{}{}", self.base_url, spec.url),
            method: spec.method,
            params: spec.params.clone(),
            data: spec.data.clone(),
        }
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(|value| value.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterceptAction {
    Pass,
    RedirectHome,
}

pub fn intercept_response(code: i32) -> InterceptAction {
    if code == 401 {
        InterceptAction::RedirectHome
    } else {
        InterceptAction::Pass
    }
}

pub fn intercept_status(status: u16) -> InterceptAction {
    if status == 401 {
        InterceptAction::RedirectHome
    } else {
        InterceptAction::Pass
    }
}
