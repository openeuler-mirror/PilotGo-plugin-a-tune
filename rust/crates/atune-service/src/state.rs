//! 应用状态，供 axum handler 注入插件客户端。
use atune_plugin::{global_client, PluginClient};

#[derive(Clone, Default)]
pub struct AppState {
    pub client: Option<PluginClient>,
}

impl AppState {
    pub fn new() -> Self {
        Self { client: global_client() }
    }

    pub fn with_client(client: PluginClient) -> Self {
