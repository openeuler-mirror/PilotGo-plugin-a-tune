//! 插件权限声明，对应 SDK common.Permission。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Permission {
    #[serde(rename = "Resource")]
    pub resource: String,
    #[serde(rename = "Operate")]
    pub operate: String,
}
