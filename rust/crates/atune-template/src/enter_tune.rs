//! 对应 server/template/enter_tune.go，按名称分发调优模板。
use serde_json::Value;

use atune_common::error::AtuneResult;

use crate::tune::common::TUNE_GROUP_APP;

pub const COMPRESS: &str = "compress";
pub const COMPRESS_EXCEPT: &str = "compress_Except_example";
pub const FFMEG: &str = "ffmpeg";
pub const FIO: &str = "fio";
pub const GCC_COMPILE: &str = "gcc_compile";
pub const GO_GC: &str = "go_gc";
pub const GRAPHICSMAGICK: &str = "graphicsmagick";
pub const IOZONE: &str = "iozone";
