//! 对应 web/src/router/index.ts。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RouteRecord {
    pub path: String,
    pub name: String,
    pub title: String,
    pub component: String,
    pub children: Vec<RouteRecord>,
}

impl RouteRecord {
