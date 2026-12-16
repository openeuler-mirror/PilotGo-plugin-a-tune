//! 数据库初始化与存储层，对应 server/db/db.go。
//!
//! 原实现依赖 MySQL 驱动；在只新增文件且不引入新依赖的前提下，
//! 这里用内存表提供等价的 CRUD 语义，并保留与原代码一致的初始化入口。
//!
//! - `manager` 负责连接参数、DSN 拼装与建库。
//! - `migrate` 负责建表语句的执行。
//! - `pool` 与 `sql` 提供查询辅助。
//! - `store` 提供全局 Database 与 `with_db` 访问器。
pub mod manager;
pub mod migrate;
pub mod pool;
pub mod sql;
pub mod store;

pub use manager::{ensure_database, mysql, mysql_url, mysqldb_init, MysqlManager};
pub use store::{with_db, Database};
