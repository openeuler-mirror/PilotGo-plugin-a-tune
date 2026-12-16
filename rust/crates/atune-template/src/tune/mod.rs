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
