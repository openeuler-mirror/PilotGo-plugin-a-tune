//! 对应 web/src/components 下的 table / myButton / atuneTemplete。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TableProps {
    pub get_data: String,
    pub get_all_data: String,
    pub search_func: String,
    pub del_func: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TablePage {
    pub total: i64,
    pub current_page: usize,
    pub page_size: usize,
    pub small: bool,
    pub background: bool,
}

impl Default for TablePage {
    fn default() -> Self {
        Self { total: 0, current_page: 1, page_size: 10, small: true, background: true }
    }
}

