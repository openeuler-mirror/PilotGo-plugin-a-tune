//! 对应 server/service/extentions.go。
use atune_plugin::extention::{Extention, ExtentionType};

pub fn get_extentions() -> Vec<Extention> {
    vec![
        Extention {
            ext_type: ExtentionType::Machine,
            name: "安装a-tune".to_string(),
            url: "/plugin/atune/atune_install".to_string(),
            permission: "plugin.atune.agent/install".to_string(),
        },
        Extention {
