//! 每个调优对象一个模块，与 Go 版 tune 包一一对应。
pub mod common;
pub mod notes;
pub mod registry;
pub mod tests;

pub mod compress;
pub mod compress_except;
pub mod ffmpeg;
pub mod fio;
pub mod gcc_compile;
pub mod go_gc;
pub mod graphicsmagick;
pub mod iozone;
pub mod kafka;
pub mod key_parameters_select;
pub mod key_parameters_select_variant;
pub mod mariadb;
pub mod memcached;
pub mod memory;
pub mod mysql_sysbench;
pub mod nginx;
pub mod open_gauss;
pub mod redis;
pub mod spark;
pub mod tensorflow_train;
pub mod tidb;
pub mod tomcat;
