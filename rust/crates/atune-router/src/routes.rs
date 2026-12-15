//! 路由表，保留路径与 Go 版 registerAPIs 一致。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteSpec {
    pub method: &'static str,
    pub path: &'static str,
    pub handler: &'static str,
    pub permission: &'static str,
}

pub fn api_routes() -> Vec<RouteSpec> {
    vec![
