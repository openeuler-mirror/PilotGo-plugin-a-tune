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
    }
}

pub fn routes() -> Vec<RouteRecord> {
    vec![
        RouteRecord::new("", "root", "", "redirect:/task"),
        RouteRecord::new("/task", "task", "任务列表", "Home").with_child(
            RouteRecord::new("detail", "taskDetail", "任务详情", "taskDetail"),
        ),
        RouteRecord::new("/template", "template", "模板列表", "atuneList"),
    ]
}

pub fn route_names() -> Vec<String> {
    routes().into_iter().map(|route| route.name).collect()
}

pub fn base_route(window_value: Option<&str>) -> String {
    window_value.unwrap_or("/").to_string()
}

pub fn redirect_target() -> &'static str {
    "/task"
}
