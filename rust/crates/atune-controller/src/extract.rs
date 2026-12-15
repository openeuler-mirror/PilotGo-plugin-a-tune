//! 请求参数辅助类型与转换。
use serde::Deserialize;

use atune_common::error::{AtuneError, AtuneResult};
use atune_common::pagination::PaginationQ;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SearchQuery {
    #[serde(default)]
    pub search: String,
    #[serde(default)]
    pub page: usize,
    #[serde(rename = "pageSize", alias = "size", default)]
    pub page_size: usize,
}

impl SearchQuery {
    pub fn pagination(&self) -> PaginationQ {
        PaginationQ::new(self.page, self.page_size)
    }

    pub fn keyword(&self) -> &str {
        self.search.as_str()
    }
}

pub fn pagination(page: usize, page_size: usize) -> PaginationQ {
    PaginationQ::new(page, page_size)
}

pub fn required_task_id(value: &str) -> AtuneResult<&str> {
    if value.trim().is_empty() {
        Err(AtuneError::invalid("taskId 不能为空"))
    } else {
        Ok(value)
    }
}

pub fn parse_id(value: &str, field: &str) -> AtuneResult<i32> {
    value
        .parse::<i32>()
        .map_err(|_| AtuneError::invalid(format!("{} 不是合法的整数", field)))
}

pub fn task_pagination(query: &atune_model::query::SearchParams) -> PaginationQ {
    PaginationQ::new(query.page, query.page_size)
}
