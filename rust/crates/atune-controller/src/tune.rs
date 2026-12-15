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

pub async fn query_tunes_no_paged() -> ApiJson {
    match tuneservice::query_tunes_no_paged() {
        Ok(data) => success(data, "获取到结果详情"),
        Err(err) => fail_error(&err),
    }
}

pub async fn query_tunes(Query(query): Query<PaginationQ>) -> ApiJson {
    let query = query.normalize();
    match tuneservice::query_tunes(&query) {
        Ok((data, total)) => paginated(data, total, &query, "获取到调优模板列表"),
        Err(err) => fail_error(&err),
    }
}

pub async fn save_tune(Json(tune): Json<Tunes>) -> ApiJson {
    if let Some(client) = global_client() {
        let filename = format!("{}.tar.gz", tune.tune_name);
        if let Err(err) = client.file_upload("./template/tar", &filename) {
            return fail_error(&err);
        }
    }
    match tuneservice::save_tune(tune) {
        Ok(()) => success_empty("已保存调优对象模板"),
        Err(err) => fail_error(&err),
    }
}

pub async fn update_tune(Json(tune): Json<Tunes>) -> ApiJson {
    match tuneservice::update_tune(tune) {
        Ok(()) => success_empty("已更新调优对象模板"),
        Err(err) => fail_error(&err),
    }
}

pub async fn delete_tune(Json(form): Json<DeleteIds>) -> ApiJson {
    match tuneservice::delete_tune(&form.ids) {
        Ok(()) => success_empty("已删除调优对象模板"),
        Err(err) => fail_error(&err),
    }
}

pub async fn search_tune(Query(params): Query<SearchParams>) -> ApiJson {
    let query = task_pagination(&params);
    match tuneservice::search_tune(params.keyword(), &query) {
        Ok((data, total)) => paginated(data, total, &query, "搜索成功"),
        Err(err) => fail_error(&err),
    }
}

pub async fn get_tune_machines() -> ApiJson {
    match tuneservice::query_tune_machines() {
        Ok(data) => success(data, "获取到可调优机器"),
        Err(err) => fail_error(&err),
    }
}
