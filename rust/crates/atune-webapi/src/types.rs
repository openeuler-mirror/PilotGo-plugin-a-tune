//! 对应 web/src/types/atune.d.ts。
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Atune {
    #[serde(default)]
    pub id: i32,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub create_time: String,
    #[serde(default)]
    pub update_time: String,
    #[serde(rename = "tuneName", default)]
