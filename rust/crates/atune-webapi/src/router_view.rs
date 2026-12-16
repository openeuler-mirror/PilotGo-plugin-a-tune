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
    pub fn new(path: &str, name: &str, title: &str, component: &str) -> Self {
        Self {
            path: path.to_string(),
            name: name.to_string(),
            title: title.to_string(),
            component: component.to_string(),
            children: Vec::new(),
        }
    }

    pub fn with_child(mut self, child: RouteRecord) -> Self {
        self.children.push(child);
        self
