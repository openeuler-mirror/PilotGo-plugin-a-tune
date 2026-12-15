//! MySQL 连接管理器，对应 db.MysqlManager 与 MysqldbInit。
use std::sync::RwLock;

use once_cell::sync::Lazy;

use atune_common::error::{AtuneError, AtuneResult};
use atune_config::server::MysqlDbInfo;

use crate::migrate;
use crate::pool::PoolConfig;
use crate::sql;

#[derive(Debug, Clone)]
pub struct MysqlManager {
