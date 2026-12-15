//! 对应 server/controller/runresult.go。
use axum::{extract::Query, Json};

use atune_model::query::{DeleteIds, TaskIdQuery, TuneResultQuery};
use atune_service::{resultanalysis, resultservice};

use crate::response::{fail_error, paginated, success, success_empty, ApiJson};
use atune_common::pagination::PaginationQ;

