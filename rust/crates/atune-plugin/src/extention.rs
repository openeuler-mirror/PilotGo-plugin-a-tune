//! 插件扩展点，对应 SDK common.MachineExtention / PageExtention。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ExtentionType {
    Machine,
    Page,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Extention {
    #[serde(rename = "Type")]
    pub ext_type: ExtentionType,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "URL")]
    pub url: String,
    #[serde(rename = "Permission")]
    pub permission: String,
}

impl Extention {
    pub fn machine(name: &str, url: &str, permission: &str) -> Self {
        Self {
            ext_type: ExtentionType::Machine,
            name: name.to_string(),
            url: url.to_string(),
            permission: permission.to_string(),
        }
    }

    pub fn page(name: &str, url: &str, permission: &str) -> Self {
        Self {
            ext_type: ExtentionType::Page,
            name: name.to_string(),
            url: url.to_string(),
            permission: permission.to_string(),
        }
    }
}
