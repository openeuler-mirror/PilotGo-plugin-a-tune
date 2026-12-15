//! 对应 server/controller/tune.go。
use axum::{extract::Query, Json};

use atune_common::pagination::PaginationQ;
use atune_model::query::{DeleteIds, NameQuery, SearchParams};
use atune_model::Tunes;
use atune_plugin::global_client;
use atune_service::tuneservice;

use crate::extract::task_pagination;
use crate::response::{fail, fail_error, paginated, success, success_empty, ApiJson};

pub async fn get_atune_all() -> ApiJson {
    let all_data = vec![
        "compress", "compress_Except_example", "ffmpeg", "fio", "gcc_compile", "go_gc",
        "graphicsmagick", "iozone", "key_parameters_select", "key_parameters_select_variant",
        "mariadb", "memcached", "memory", "mysql_sysbench", "nginx", "openGauss", "redis",
        "spark", "tensorflow_train", "tidb", "tomcat",
    ];
    success(all_data, "获取到全部的可调优业务名称")
}

pub async fn get_atune_info(Query(query): Query<NameQuery>) -> ApiJson {
    match atune_template::enter_tune::get_tune_info(&query.name) {
        Some(info) => success(info, "获取到调优步骤信息"),
        None => fail("未找到可调优的业务名称"),
    }
}

