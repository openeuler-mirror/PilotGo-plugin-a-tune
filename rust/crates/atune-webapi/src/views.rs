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
