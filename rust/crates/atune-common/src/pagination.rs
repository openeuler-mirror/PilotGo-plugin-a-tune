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

impl PaginationQ {
    pub fn new(page: usize, page_size: usize) -> Self {
        Self { page, page_size }.normalize()
    }

    pub fn normalize(mut self) -> Self {
        if self.page == 0 {
            self.page = 1;
        }
        if self.page_size == 0 {
            self.page_size = 10;
        }
        if self.page_size > 1000 {
            self.page_size = 1000;
        }
        self
    }

    pub fn offset(&self) -> usize {
        self.page.saturating_sub(1).saturating_mul(self.page_size)
    }

    pub fn limit(&self) -> usize {
        self.page_size
    }

    pub fn total_pages(&self, total: i64) -> usize {
        if self.page_size == 0 {
            return 0;
        }
        ((total as usize) + self.page_size - 1) / self.page_size
    }
}
