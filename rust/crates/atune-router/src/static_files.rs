//! 静态资源与前端 history 路由回退，对应 StaticRouter。
use std::fs;
use std::path::PathBuf;

use axum::extract::Path;
use axum::http::{StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};

pub const STATIC_DIR: &str = "../web/dist/static";
pub const INDEX_FILE: &str = "../web/dist/index.html";

