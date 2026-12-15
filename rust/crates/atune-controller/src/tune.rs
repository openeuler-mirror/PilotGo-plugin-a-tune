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
