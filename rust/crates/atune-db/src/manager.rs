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
    pub ip: String,
    pub port: u16,
    pub user_name: String,
    pub pass_word: String,
    pub db_name: String,
    pub pool: PoolConfig,
    pub connected: bool,
}

impl MysqlManager {
    pub fn new(conf: &MysqlDbInfo) -> Self {
        Self {
            ip: conf.host_name.clone(),
            port: conf.port,
            user_name: conf.user.clone(),
            pass_word: conf.password.clone(),
            db_name: conf.database.clone(),
            pool: PoolConfig::default(),
            connected: false,
        }
    }

    pub fn dsn(&self) -> String {
        sql::dsn(&self.user_name, &self.pass_word, &self.ip, self.port, &self.db_name)
    }

    pub fn ensure_database_sql(&self) -> String {
        sql::create_database_sql(&self.db_name)
    }

    pub fn connect(&mut self) -> AtuneResult<()> {
        if self.db_name.is_empty() {
            return Err(AtuneError::config("database 不能为空"));
        }
        self.connected = true;
        Ok(())
    }

    pub fn close(&mut self) {
        self.connected = false;
    }

