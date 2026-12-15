//! 对应 server/controller/runresult.go。
use axum::{extract::Query, Json};

use atune_model::query::{DeleteIds, TaskIdQuery, TuneResultQuery};
use atune_service::{resultanalysis, resultservice};

use crate::response::{fail_error, paginated, success, success_empty, ApiJson};
use atune_common::pagination::PaginationQ;

pub async fn query_results(Query(query): Query<TaskIdQuery>) -> ApiJson {
    if query.task_id.is_empty() {
        return crate::response::fail("taskId 不能为空");
    }
    match resultservice::search_result_by_task_id(&query.task_id) {
        Ok(data) => success(data, "获取到结果详情"),
        Err(err) => fail_error(&err),
    }
}

pub async fn delete_result(Json(form): Json<DeleteIds>) -> ApiJson {
    match resultservice::delete_result(&form.ids) {
        Ok(()) => success_empty("已删除"),
        Err(err) => fail_error(&err),
    }
}

pub async fn query_tune_results(Query(query): Query<TuneResultQuery>) -> ApiJson {
    match resultanalysis::get_result_analysis(&query.task_id, &query.uuid) {
        Ok(data) => success(data, "获取到调优分析详情"),
        Err(err) => fail_error(&err),
    }
}

pub fn empty_page() -> ApiJson {
    paginated(Vec::<serde_json::Value>::new(), 0, &PaginationQ::default(), "暂无数据")
}
