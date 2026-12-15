//! 对应 web/vite.config.ts。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyRule {
    pub prefix: String,
    pub target: String,
    pub change_origin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildOptions {
    pub out_dir: String,
    pub assets_dir: String,
    pub sourcemap: bool,
    pub chunk_size_warning_limit: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViteConfig {
    pub port: u16,
    pub https: bool,
    pub cors: bool,
    pub base: String,
    pub alias: String,
    pub proxy: ProxyRule,
    pub build: BuildOptions,
}

pub fn default_config() -> ViteConfig {
    ViteConfig {
        port: 8080,
        https: false,
        cors: true,
        base: "/plugin/atune/".to_string(),
        alias: "@/src".to_string(),
        proxy: ProxyRule {
            prefix: "/plugin/atune".to_string(),
            target: "http://localhost:8099".to_string(),
