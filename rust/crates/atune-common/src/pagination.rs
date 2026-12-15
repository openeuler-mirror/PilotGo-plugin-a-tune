//! 分页参数，对应 SDK response.PaginationQ。
use serde::{Deserialize, Serialize};

fn default_page() -> usize {
    1
}

fn default_size() -> usize {
    10
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationQ {
    #[serde(default = "default_page")]
    pub page: usize,
    #[serde(default = "default_size", rename = "pageSize", alias = "size")]
    pub page_size: usize,
}

impl Default for PaginationQ {
    fn default() -> Self {
        Self { page: 1, page_size: 10 }
    }
}
