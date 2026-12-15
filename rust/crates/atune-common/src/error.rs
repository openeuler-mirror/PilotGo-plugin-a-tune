//! 统一错误类型，替换 Go 中散落的 errors.New 字符串错误。

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AtuneError {
    #[error("配置错误: {0}")]
    Config(String),
    #[error("数据库错误: {0}")]
    Database(String),
    #[error("未找到: {0}")]
    NotFound(String),
    #[error("参数错误: {0}")]
