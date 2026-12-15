//! 连接池参数，对应 db.SetMaxIdleConns(10) / SetMaxOpenConns(100)。
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Clone)]
pub struct PoolConfig {
    pub max_idle: u32,
    pub max_open: u32,
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self { max_idle: 10, max_open: 100 }
    }
}

#[derive(Debug)]
pub struct PoolStats {
    in_use: AtomicUsize,
    idle: AtomicUsize,
    max_open: u32,
}

impl PoolStats {
    pub fn new(max_open: u32) -> Self {
