//! axum Router 构建，对应 setupRouter / registerAPIs。
use axum::routing::{delete, get, post};
use axum::{middleware, Router};

use atune_controller::{atunemanage, runresult, task, tune};

use crate::middleware::request_logger;
use crate::static_files;

pub fn build_router() -> Router {
    Router::new()
        .route("/plugin/atune/atune_install", post(atunemanage::atune_client_install))
        .route("/plugin/atune/atune_uninstall", post(atunemanage::atune_client_remove))
        .route("/plugin/atune/all", get(tune::get_atune_all))
        .route("/plugin/atune/info", get(tune::get_atune_info))
        .route("/plugin/atune/tunes", get(tune::query_tunes))
        .route("/plugin/atune/tunes_noPaged", get(tune::query_tunes_no_paged))
        .route("/plugin/atune/save_tune", post(tune::save_tune))
        .route("/plugin/atune/update_tune", post(tune::update_tune))
        .route("/plugin/atune/delete_tune", delete(tune::delete_tune))
        .route("/plugin/atune/search_tune", get(tune::search_tune))
        .route("/plugin/atune/tune_machine", get(tune::get_tune_machines))
        .route("/plugin/atune/task_run", post(task::start_task))
        .route("/plugin/atune/task_new", post(task::creat_task))
        .route("/plugin/atune/tasks", get(task::task_lists))
        .route("/plugin/atune/task_delete", delete(task::delete_task))
        .route("/plugin/atune/task_search", get(task::search_task))
        .route("/plugin/atune/result", get(runresult::query_results))
        .route("/plugin/atune/tune_result", get(runresult::query_tune_results))
        .route("/plugin/atune/result_delete", delete(runresult::delete_result))
        .route("/plugin/atune/static/*path", get(static_files::serve_static))
        .route("/plugin/atune", get(static_files::serve_index))
        .fallback(static_files::fallback)
        .layer(middleware::from_fn(request_logger))
}

pub fn registered_routes() -> Vec<String> {
    crate::routes::api_routes()
        .iter()
        .map(|route| format!("{} {}", route.method, route.path))
        .collect()
}

pub fn router_summary() -> String {
    format!("registered {} api routes", crate::routes::route_count())
}
