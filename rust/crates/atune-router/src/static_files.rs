//! 静态资源与前端 history 路由回退，对应 StaticRouter。
use std::fs;
use std::path::PathBuf;

use axum::extract::Path;
use axum::http::{StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};

pub const STATIC_DIR: &str = "../web/dist/static";
pub const INDEX_FILE: &str = "../web/dist/index.html";

pub fn read_index() -> String {
    fs::read_to_string(INDEX_FILE).unwrap_or_else(|_| {
        "<html><body><h1>PilotGo a-tune</h1><p>web/dist/index.html 未构建</p></body></html>"
            .to_string()
    })
}

pub async fn serve_index() -> Html<String> {
    Html(read_index())
}

pub async fn serve_static(Path(path): Path<String>) -> Response {
    let file = PathBuf::from(STATIC_DIR).join(&path);
    match fs::read(&file) {
        Ok(bytes) => {
            let content_type = content_type(&path);
            ([(axum::http::header::CONTENT_TYPE, content_type)], bytes).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, format!("static {} not found", path)).into_response(),
    }
}

pub async fn fallback(uri: Uri) -> Response {
    if uri.path().starts_with("/plugin/atune/static") {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    Html(read_index()).into_response()
}

pub fn content_type(path: &str) -> &'static str {
    if path.ends_with(".js") {
        "application/javascript"
    } else if path.ends_with(".css") {
        "text/css"
    } else if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else {
        "application/octet-stream"
    }
}
