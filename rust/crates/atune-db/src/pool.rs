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
        Self { in_use: AtomicUsize::new(0), idle: AtomicUsize::new(0), max_open }
    }

    pub fn acquire(&self) -> bool {
        let current = self.in_use.load(Ordering::SeqCst);
        if current >= self.max_open as usize {
            return false;
        }
        self.in_use.fetch_add(1, Ordering::SeqCst);
        true
    }

    pub fn release(&self) {
        let current = self.in_use.load(Ordering::SeqCst);
        if current > 0 {
            self.in_use.fetch_sub(1, Ordering::SeqCst);
        }
    }

    pub fn snapshot(&self) -> (usize, usize) {
        (self.in_use.load(Ordering::SeqCst), self.idle.load(Ordering::SeqCst))
    }
}
