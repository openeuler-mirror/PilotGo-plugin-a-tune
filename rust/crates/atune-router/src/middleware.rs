//! 请求日志中间件，对应 logger.RequestLogger。
use axum::http::Request;
use axum::middleware::Next;
use axum::response::Response;

pub async fn request_logger<B>(request: Request<B>, next: Next<B>) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let response = next.run(request).await;
    atune_common::logger::request(method.as_str(), &path, response.status().as_u16());
    response
}

pub fn is_plugin_api(path: &str) -> bool {
    path.starts_with("/plugin/atune/")
}

pub fn is_static(path: &str) -> bool {
    path.starts_with("/plugin/atune/static")
}
