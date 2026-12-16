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
        Self { client: Some(client) }
    }

    pub fn require_client(&self) -> atune_common::error::AtuneResult<PluginClient> {
        self.client
            .clone()
            .ok_or_else(|| atune_common::error::AtuneError::remote("插件客户端尚未初始化"))
    }

    pub fn is_ready(&self) -> bool {
        self.client.is_some()
    }
}
