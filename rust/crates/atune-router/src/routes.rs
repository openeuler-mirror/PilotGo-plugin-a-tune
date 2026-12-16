//! 路由表，保留路径与 Go 版 registerAPIs 一致。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteSpec {
    pub method: &'static str,
    pub path: &'static str,
    pub handler: &'static str,
    pub permission: &'static str,
}

pub fn api_routes() -> Vec<RouteSpec> {
    vec![
        RouteSpec { method: "POST", path: "/plugin/atune/atune_install", handler: "atune_client_install", permission: "plugin.atune.agent/install" },
        RouteSpec { method: "POST", path: "/plugin/atune/atune_uninstall", handler: "atune_client_remove", permission: "plugin.atune.agent/uninstall" },
        RouteSpec { method: "GET", path: "/plugin/atune/all", handler: "get_atune_all", permission: "plugin.atune.page/menu" },
        RouteSpec { method: "GET", path: "/plugin/atune/info", handler: "get_atune_info", permission: "plugin.atune.page/menu" },
        RouteSpec { method: "GET", path: "/plugin/atune/tunes", handler: "query_tunes", permission: "plugin.atune.page/menu" },
        RouteSpec { method: "GET", path: "/plugin/atune/tunes_noPaged", handler: "query_tunes_no_paged", permission: "plugin.atune.page/menu" },
        RouteSpec { method: "POST", path: "/plugin/atune/save_tune", handler: "save_tune", permission: "atune_operate/button" },
        RouteSpec { method: "POST", path: "/plugin/atune/update_tune", handler: "update_tune", permission: "atune_operate/button" },
        RouteSpec { method: "DELETE", path: "/plugin/atune/delete_tune", handler: "delete_tune", permission: "atune_operate/button" },
        RouteSpec { method: "GET", path: "/plugin/atune/search_tune", handler: "search_tune", permission: "plugin.atune.page/menu" },
        RouteSpec { method: "GET", path: "/plugin/atune/tune_machine", handler: "get_tune_machines", permission: "plugin.atune.page/menu" },
        RouteSpec { method: "POST", path: "/plugin/atune/task_run", handler: "start_task", permission: "atune_operate/button" },
        RouteSpec { method: "POST", path: "/plugin/atune/task_new", handler: "creat_task", permission: "atune_operate/button" },
        RouteSpec { method: "GET", path: "/plugin/atune/tasks", handler: "task_lists", permission: "plugin.atune.page/menu" },
        RouteSpec { method: "DELETE", path: "/plugin/atune/task_delete", handler: "delete_task", permission: "atune_operate/button" },
        RouteSpec { method: "GET", path: "/plugin/atune/task_search", handler: "search_task", permission: "plugin.atune.page/menu" },
        RouteSpec { method: "GET", path: "/plugin/atune/result", handler: "query_results", permission: "plugin.atune.page/menu" },
        RouteSpec { method: "GET", path: "/plugin/atune/tune_result", handler: "query_tune_results", permission: "plugin.atune.page/menu" },
        RouteSpec { method: "DELETE", path: "/plugin/atune/result_delete", handler: "delete_result", permission: "atune_operate/button" },
    ]
}

pub fn static_routes() -> Vec<RouteSpec> {
    vec![
        RouteSpec { method: "GET", path: "/plugin/atune/static/*path", handler: "serve_static", permission: "" },
        RouteSpec { method: "GET", path: "/plugin/atune", handler: "serve_index", permission: "" },
    ]
}

pub fn route_paths() -> Vec<&'static str> {
    api_routes().iter().map(|route| route.path).collect()
}

pub fn route_count() -> usize {
    api_routes().len()
}
