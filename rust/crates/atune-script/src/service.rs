//! systemd 单元，对应 server/scripts/PilotGo-plugin-a-tune.service。
use crate::model::ServiceUnit;

/// 默认安装前缀 /opt/PilotGo/plugin/a-tune/server。
pub const INSTALL_PREFIX: &str = "/opt/PilotGo/plugin/a-tune/server";

/// 构造 systemd 单元描述，字段保持与原始 .service 文件一致。
pub fn service_unit() -> ServiceUnit {
    ServiceUnit {
        description: "PilotGo plugin a-tune".to_string(),
        requires: "network-online.target".to_string(),
        after: "network-online.target".to_string(),
        service_type: "simple".to_string(),
        restart: "always".to_string(),
        restart_sec: "3s".to_string(),
        working_directory: INSTALL_PREFIX.to_string(),
        exec_start: format!("{}/PilotGo-plugin-a-tune", INSTALL_PREFIX),
    }
}

/// 将单元渲染为可直接写入 /usr/lib/systemd/system 的文本。
pub fn service_unit_text() -> String {
    let unit = service_unit();
    format!(
        "[Unit]\nDescription={description}\nRequires={requires}\nAfter={after}\n\n[Service]\nType={service_type}\nRestart={restart}\nRestartSec={restart_sec}\nWorkingDirectory={workdir}\nExecStart={exec}\n",
        description = unit.description,
        requires = unit.requires,
        after = unit.after,
        service_type = unit.service_type,
        restart = unit.restart,
        restart_sec = unit.restart_sec,
        workdir = unit.working_directory,
        exec = unit.exec_start,
    )
}

/// 单元文件名。
pub fn unit_filename() -> &'static str {
    "PilotGo-plugin-a-tune.service"
}

/// 安装单元的目录。
pub fn unit_dir() -> &'static str {
    "/usr/lib/systemd/system"
}

/// 生成安装单元的完整命令。
pub fn install_command() -> String {
    format!(
        "cp {}/{} {}",
        INSTALL_PREFIX,
        unit_filename(),
        unit_dir()
    )
}
