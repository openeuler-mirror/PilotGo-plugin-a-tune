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
            ext_type: ExtentionType::Machine,
            name: "卸载a-tune".to_string(),
            url: "/plugin/atune/atune_uninstall".to_string(),
            permission: "plugin.atune.agent/uninstall".to_string(),
        },
        Extention {
            ext_type: ExtentionType::Page,
            name: "任务列表".to_string(),
            url: "/task".to_string(),
            permission: "plugin.atune.page/menu".to_string(),
        },
        Extention {
            ext_type: ExtentionType::Page,
            name: "调优模板".to_string(),
            url: "/template".to_string(),
            permission: "plugin.atune.page/menu".to_string(),
        },
    ]
}

pub fn machine_extentions() -> Vec<Extention> {
    get_extentions()
        .into_iter()
        .filter(|item| item.ext_type == ExtentionType::Machine)
        .collect()
}

pub fn page_extentions() -> Vec<Extention> {
    get_extentions()
        .into_iter()
        .filter(|item| item.ext_type == ExtentionType::Page)
        .collect()
}
