//! axum Router 构建，对应 setupRouter / registerAPIs。
use axum::routing::{delete, get, post};
use axum::{middleware, Router};

use atune_controller::{atunemanage, runresult, task, tune};

use crate::middleware::request_logger;
use crate::static_files;

pub fn build_router() -> Router {
    Router::new()
        .route("/plugin/atune/atune_install", post(atunemanage::atune_client_install))
