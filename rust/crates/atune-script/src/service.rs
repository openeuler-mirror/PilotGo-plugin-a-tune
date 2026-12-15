//! systemd 单元，对应 server/scripts/PilotGo-plugin-a-tune.service。
use crate::model::ServiceUnit;

/// 默认安装前缀 /opt/PilotGo/plugin/a-tune/server。
pub const INSTALL_PREFIX: &str = "/opt/PilotGo/plugin/a-tune/server";

/// 构造 systemd 单元描述，字段保持与原始 .service 文件一致。
pub fn service_unit() -> ServiceUnit {
    ServiceUnit {
        description: "PilotGo plugin a-tune".to_string(),
        requires: "network-online.target".to_string(),
