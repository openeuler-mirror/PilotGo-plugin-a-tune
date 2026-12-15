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
