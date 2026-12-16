//! 已安装 a-tune 客户端的机器，对应 model.AtuneClient。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AtuneClient {
    #[serde(default)]
    pub id: i32,
    #[serde(default)]
    pub machine_uuid: String,
}

impl AtuneClient {
    pub fn new(uuid: &str) -> Self {
        Self { id: 0, machine_uuid: uuid.to_string() }
    }
}
