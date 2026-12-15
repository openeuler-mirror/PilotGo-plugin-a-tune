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

    pub fn is_connected(&self) -> bool {
        self.connected
    }
}

static GLOBAL_MANAGER: Lazy<RwLock<Option<MysqlManager>>> = Lazy::new(|| RwLock::new(None));

pub fn mysqldb_init(conf: &MysqlDbInfo) -> AtuneResult<()> {
    ensure_database(conf)?;
    let mut manager = MysqlManager::new(conf);
    manager.connect()?;
    {
        let mut guard = GLOBAL_MANAGER.write().unwrap_or_else(|e| e.into_inner());
        *guard = Some(manager);
    }
    migrate::run_all()?;
    Ok(())
}

pub fn ensure_database(conf: &MysqlDbInfo) -> AtuneResult<String> {
    if conf.database.is_empty() {
        return Err(AtuneError::config("mysql.database 不能为空"));
    }
    Ok(sql::create_database_sql(&conf.database))
}

pub fn mysql() -> Option<MysqlManager> {
    let guard = GLOBAL_MANAGER.read().unwrap_or_else(|e| e.into_inner());
    guard.clone()
}

pub fn mysql_url() -> Option<String> {
    mysql().map(|manager| manager.dsn())
}

pub fn reset() {
    let mut guard = GLOBAL_MANAGER.write().unwrap_or_else(|e| e.into_inner());
    *guard = None;
}
