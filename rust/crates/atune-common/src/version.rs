//! 版本与插件标识常量。

pub const PLUGIN_NAME: &str = "PilotGo-plugin-a-tune";
pub const PLUGIN_SHORT_NAME: &str = "atune";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GREETING: &str = "hello atune";
pub const STATIC_PREFIX: &str = "/plugin/atune/static";
pub const WEB_INDEX: &str = "../web/dist/index.html";

pub fn banner() -> String {
    format!("{} ({}) v{}", PLUGIN_NAME, PLUGIN_SHORT_NAME, VERSION)
}

pub fn is_atune_path(path: &str) -> bool {
    path.starts_with("/plugin/atune")
}
