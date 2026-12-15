//! 对应 server/controller/task.go。
use axum::{extract::Query, Json};

use atune_common::pagination::PaginationQ;
use atune_dao::runresultdao;
use atune_model::query::{CreateTaskForm, DeleteIds, SearchParams, StartTaskForm};
use atune_service::{taskservice, tuneservice};

use crate::response::{fail, fail_error, paginated, success_empty, ApiJson};
use crate::extract::task_pagination;

pub async fn start_task(Json(form): Json<StartTaskForm>) -> ApiJson {
    let uuids = match runresultdao::get_result_uuid_by_task_id(&form.task_id.to_string()) {
