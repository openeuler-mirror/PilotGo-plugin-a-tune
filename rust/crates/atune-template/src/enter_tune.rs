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
pub const KAFKA: &str = "kafka";
pub const KEY_PARAMETERS_SELECT: &str = "key_parameters_select";
pub const KEY_PARAMETERS_SELECT_VARIANT: &str = "key_parameters_select_variant";
pub const MARIADB: &str = "mariadb";
pub const MEMCACHED: &str = "memcached";
pub const MEMORY: &str = "memory";
pub const MYSQL_SYSBENCH: &str = "mysql_sysbench";
pub const NGINX: &str = "nginx";
pub const OPEN_GAUSS: &str = "openGauss";
pub const REDIS: &str = "redis";
pub const SPARK: &str = "spark";
pub const TENSORFLOW_TRAIN: &str = "tensorflow_train";
pub const TIDB: &str = "tidb";
pub const TOMCAT: &str = "tomcat";

