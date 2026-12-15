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
