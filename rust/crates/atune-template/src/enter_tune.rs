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

pub fn get_tune_info(tune_name: &str) -> Option<Value> {
    let group = &*TUNE_GROUP_APP;
    let value = match tune_name {
        COMPRESS => serde_json::to_value(group.compress.info()).ok()?,
        COMPRESS_EXCEPT => serde_json::to_value(group.compress_except.info()).ok()?,
        FFMEG => serde_json::to_value(group.ffmpeg.info()).ok()?,
        FIO => serde_json::to_value(group.fio.info()).ok()?,
        GCC_COMPILE => serde_json::to_value(group.gcc_compile.info()).ok()?,
        GO_GC => serde_json::to_value(group.go_gc.info()).ok()?,
        GRAPHICSMAGICK => serde_json::to_value(group.graphicsmagick.info()).ok()?,
        IOZONE => serde_json::to_value(group.iozone.info()).ok()?,
        KAFKA => serde_json::to_value(group.kafka.info()).ok()?,
        KEY_PARAMETERS_SELECT => serde_json::to_value(group.key_parameters_select.info()).ok()?,
        KEY_PARAMETERS_SELECT_VARIANT => {
            serde_json::to_value(group.key_parameters_select_variant.info()).ok()?
        }
        MARIADB => serde_json::to_value(group.mariadb.info()).ok()?,
        MEMCACHED => serde_json::to_value(group.memcached.info()).ok()?,
        MEMORY => serde_json::to_value(group.memory.info()).ok()?,
        MYSQL_SYSBENCH => serde_json::to_value(group.mysql_sysbench.info()).ok()?,
        NGINX => serde_json::to_value(group.nginx.info()).ok()?,
        OPEN_GAUSS => serde_json::to_value(group.open_gauss.info()).ok()?,
        REDIS => serde_json::to_value(group.redis.info()).ok()?,
        SPARK => serde_json::to_value(group.spark.info()).ok()?,
        TENSORFLOW_TRAIN => serde_json::to_value(group.tensorflow_train.info()).ok()?,
        TIDB => serde_json::to_value(group.tidb.info()).ok()?,
        TOMCAT => serde_json::to_value(group.tomcat.info()).ok()?,
        _ => return None,
    };
    Some(value)
}

pub fn prepare(tune_name: &str) -> AtuneResult<()> {
    match tune_name {
        GCC_COMPILE => TUNE_GROUP_APP.gcc_compile.prepare(),
        _ => Ok(()),
    }
}

pub fn start_tune(tune_name: &str) -> AtuneResult<()> {
    match tune_name {
        GCC_COMPILE => TUNE_GROUP_APP.gcc_compile.start_tune(),
        _ => Ok(()),
    }
}

pub fn restore(tune_name: &str) -> AtuneResult<()> {
    match tune_name {
        GCC_COMPILE => TUNE_GROUP_APP.gcc_compile.restore(),
        _ => Ok(()),
    }
}

pub fn all_tune_names() -> Vec<&'static str> {
    crate::tune::registry::all_names()
}
