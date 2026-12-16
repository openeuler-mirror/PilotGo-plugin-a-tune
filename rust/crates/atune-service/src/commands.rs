//! 常量定义，对应 atunemanageservice.go / resultservice.go / taskservice.go。

pub const RESULT_OPT_MSG: [&str; 2] = ["安装成功", "卸载成功"];

pub const COMMAND_INSTALL_TYPE: &str = "install";
pub const COMMAND_UNINSTALL_TYPE: &str = "uninstall";

pub const COMMAND_INSTALL_CMD: &str = "yum install -y atune atune-engine && (echo '安装成功'; sed -i '59s/true/false/; 66s/true/false/' /etc/atuned/atuned.cnf; sed -i '22s/true/false/' /etc/atuned/engine.cnf; systemctl restart atuned; systemctl restart atune-engine) || echo '安装失败'";

pub const COMMAND_UNINSTALL_CMD: &str = "yum remove -y atune atune-engine && echo '卸载成功' || echo '卸载失败'";

pub const IS_SUCCESS_WAITING: &str = "waiting";
pub const IS_SUCCESS_RUNNING: &str = "running";
pub const IS_SUCCESS_FAIL: &str = "fail";
pub const IS_SUCCESS_SUCCESS: &str = "success";

