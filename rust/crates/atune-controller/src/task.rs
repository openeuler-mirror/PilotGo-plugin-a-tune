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
        Ok(uuids) => uuids,
        Err(err) => return fail_error(&err),
    };
    if uuids.is_empty() {
        return fail("未找到相应的机器");
    }
    let commands = match tuneservice::get_command_by_id(form.tune_id) {
        Ok(commands) => commands,
        Err(err) => return fail_error(&err),
    };
    if let Err(err) = taskservice::update_task_status(form.task_id, atune_service::TASK_RUNNING) {
        return fail_error(&err);
    }
    match taskservice::run_task(form.task_id, form.tune_id, commands, uuids).await {
        Ok(()) => success_empty("已启动执行任务"),
        Err(err) => fail_error(&err),
    }
}

pub async fn creat_task(Json(form): Json<CreateTaskForm>) -> ApiJson {
    match taskservice::save_task(&form.task_name, &form.description, &form.machine_uuids, form.tune_id) {
        Ok(()) => success_empty("指令下发完成"),
        Err(err) => fail_error(&err),
    }
}

pub async fn task_lists(Query(query): Query<PaginationQ>) -> ApiJson {
    let query = query.normalize();
    match taskservice::query_task_lists(&query) {
        Ok((data, total)) => paginated(data, total, &query, "获取到任务列表"),
        Err(err) => fail_error(&err),
    }
}

pub async fn delete_task(Json(form): Json<DeleteIds>) -> ApiJson {
    match taskservice::delete_task(&form.ids) {
        Ok(()) => success_empty("已删除任务"),
        Err(err) => fail_error(&err),
    }
}

pub async fn search_task(Query(params): Query<SearchParams>) -> ApiJson {
    let query = task_pagination(&params);
    match taskservice::search_task(params.keyword(), &query) {
        Ok((data, total)) => paginated(data, total, &query, "搜索成功"),
        Err(err) => fail_error(&err),
    }
}
