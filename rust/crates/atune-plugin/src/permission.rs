//! 插件权限声明，对应 SDK common.Permission。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Permission {
    #[serde(rename = "Resource")]
    pub resource: String,
    #[serde(rename = "Operate")]
    pub operate: String,
}

impl Permission {
    pub fn new(resource: &str, operate: &str) -> Self {
        Self { resource: resource.to_string(), operate: operate.to_string() }
    }

    pub fn key(&self) -> String {
        format!("{}/{}", self.resource, self.operate)
    }
}
