//! 分页参数，对应 SDK response.PaginationQ。
use serde::{Deserialize, Serialize};

fn default_page() -> usize {
    1
}

fn default_size() -> usize {
    10
}

#[derive(Debug, Clone, Serialize, Deserialize)]
