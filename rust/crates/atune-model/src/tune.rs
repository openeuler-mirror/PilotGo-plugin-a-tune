//! 调优模板，对应 model.Tunes。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Tunes {
    #[serde(default)]
    pub id: i32,
    #[serde(rename = "tuneName", default)]
    pub tune_name: String,
    #[serde(default)]
