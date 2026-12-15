//! 对应 web/src/views 下的页面模型与交互状态。
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::types::{Atune, Task};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtuneListModel {
    pub tunes: Vec<Atune>,
    pub selected: Option<Atune>,
    pub dialog_visible: bool,
    pub dialog_type: String,
    pub title: String,
    pub width: String,
    pub is_update: bool,
}

impl Default for AtuneListModel {
    fn default() -> Self {
        Self {
            tunes: Vec::new(),
            selected: None,
            dialog_visible: false,
            dialog_type: "edit".to_string(),
            title: "调优模板信息".to_string(),
            width: "50%".to_string(),
            is_update: false,
        }
    }
}

impl AtuneListModel {
