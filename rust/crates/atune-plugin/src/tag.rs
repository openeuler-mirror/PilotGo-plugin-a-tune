//! 机器标签回调，对应 SDK common.Tag / OnGetTags。
use std::sync::Arc;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TagType {
    Ok,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tag {
    #[serde(rename = "UUID")]
    pub uuid: String,
    #[serde(rename = "Type")]
    pub tag_type: TagType,
    #[serde(rename = "Data")]
    pub data: String,
}

impl Tag {
    pub fn ok(uuid: &str) -> Self {
        Self { uuid: uuid.to_string(), tag_type: TagType::Ok, data: "atune".to_string() }
    }

    pub fn error(uuid: &str) -> Self {
        Self { uuid: uuid.to_string(), tag_type: TagType::Error, data: String::new() }
    }
}

pub type TagCallback = dyn Fn(Vec<String>) -> Vec<Tag> + Send + Sync + 'static;

pub fn callback_arc<F>(f: F) -> Arc<TagCallback>
where
    F: Fn(Vec<String>) -> Vec<Tag> + Send + Sync + 'static,
{
    Arc::new(f)
}
