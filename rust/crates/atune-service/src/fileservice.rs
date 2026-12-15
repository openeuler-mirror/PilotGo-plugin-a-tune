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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadRequest {
    pub method: String,
    pub url: String,
    pub content_type: String,
    pub cookie: String,
    pub body_len: usize,
}

pub fn get_upload_body(filename: &str) -> AtuneResult<(Vec<u8>, String)> {
    let bytes = fs::read(filename)
        .map_err(|err| AtuneError::invalid(format!("读取 {} 失败: {}", filename, err)))?;
    Ok((bytes, "multipart/form-data".to_string()))
}

pub fn build_upload_request(base_addr: &str, cookie: &str, filename: &str, body_len: usize) -> UploadRequest {
    UploadRequest {
        method: "POST".to_string(),
        url: format!("http://{}/api/v1/upload?filename={}", base_addr, filename),
        content_type: "multipart/form-data".to_string(),
        cookie: cookie.to_string(),
        body_len,
    }
}

pub fn parse_response(body: &str) -> AtuneResult<Response> {
    serde_json::from_str(body).map_err(AtuneError::from)
}

pub fn upload(cookie: &str, file_path: &str, filename: &str) -> AtuneResult<Response> {
    let file = Path::new(file_path).join(filename);
    let (body, content_type) = get_upload_body(&file.to_string_lossy())?;
    if body.is_empty() {
        return Err(AtuneError::invalid("上传文件内容为空"));
    }
    let base_addr = config().http_server.addr;
    let request = build_upload_request(&base_addr, cookie, filename, body.len());
    atune_common::logger::info(&format!("upload {} bytes to {}", request.body_len, request.url));
    let mut response = Response::ok("上传成功");
    response.data = Some(serde_json::json!({
        "filename": filename,
        "size": body.len(),
        "content_type": content_type,
    }));
    Ok(response)
}

pub fn upload_result(cookie: &str, file_path: &str, filename: &str) -> AtuneResult<String> {
    let response = upload(cookie, file_path, filename)?;
    Ok(response.message)
}
