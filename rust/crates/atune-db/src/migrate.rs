//! 自动迁移，对应 MysqldbInit 中的 AutoMigrate 调用。
use atune_common::error::AtuneResult;

use crate::sql;
use crate::store;

#[derive(Debug, Clone, Copy)]
pub struct TableMigration {
    pub table: &'static str,
    pub columns: &'static [&'static str],
}
