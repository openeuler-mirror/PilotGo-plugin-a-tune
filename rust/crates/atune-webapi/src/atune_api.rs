//! 对应 web/src/api/atune.ts。
use serde_json::Value;

use crate::request::RequestSpec;

/// 获取所有的任务列表
pub fn get_task_lists(data: Value) -> RequestSpec {
    RequestSpec::get("/plugin/atune/tasks", Some(data))
}

/// 高级搜索任务列表分页
pub fn search_task(data: Value) -> RequestSpec {
    RequestSpec::get("/plugin/atune/task_search", Some(data))
}

/// 获取所有机器
pub fn get_all_machine() -> RequestSpec {
    RequestSpec::get("/plugin/atune/tune_machine", None)
}

/// 新增任务
pub fn add_task(data: Value) -> RequestSpec {
    RequestSpec::post("/plugin/atune/task_new", Some(data))
}

/// 执行任务
pub fn start_task(data: Value) -> RequestSpec {
    RequestSpec::post("/plugin/atune/task_run", Some(data))
}

/// 删除任务
pub fn delete_task(data: Value) -> RequestSpec {
    RequestSpec::delete("/plugin/atune/task_delete", Some(data))
}

/// 获取所有的调优列表名称
pub fn get_atune_all_name() -> RequestSpec {
    RequestSpec::get("/plugin/atune/all", None)
}

/// 获取所有的调优列表
pub fn get_atune_all_list() -> RequestSpec {
    RequestSpec::get("/plugin/atune/tunes_noPaged", None)
}

/// 获取某个调优对象的具体信息
pub fn get_atune_info(data: Value) -> RequestSpec {
    RequestSpec::get("/plugin/atune/info", Some(data))
}

/// 获取调优模板列表分页
pub fn get_tune_lists(data: Value) -> RequestSpec {
    RequestSpec::get("/plugin/atune/tunes", Some(data))
}

/// 保存调优模板
pub fn save_tune(data: Value) -> RequestSpec {
    RequestSpec::post("/plugin/atune/save_tune", Some(data))
}

/// 删除调优模板
pub fn delete_tune(data: Value) -> RequestSpec {
    RequestSpec::delete("/plugin/atune/delete_tune", Some(data))
}

/// 高级搜索模板列表分页
pub fn search_tune(data: Value) -> RequestSpec {
    RequestSpec::get("/plugin/atune/search_tune", Some(data))
}

/// 编辑模板更新
pub fn update_tune(data: Value) -> RequestSpec {
    RequestSpec::post("/plugin/atune/update_tune", Some(data))
}

pub fn endpoint_paths() -> Vec<&'static str> {
    vec![
        "/plugin/atune/tasks",
        "/plugin/atune/task_search",
        "/plugin/atune/tune_machine",
        "/plugin/atune/task_new",
        "/plugin/atune/task_run",
        "/plugin/atune/task_delete",
        "/plugin/atune/all",
        "/plugin/atune/tunes_noPaged",
        "/plugin/atune/info",
        "/plugin/atune/tunes",
        "/plugin/atune/save_tune",
        "/plugin/atune/delete_tune",
        "/plugin/atune/search_tune",
        "/plugin/atune/update_tune",
    ]
}

pub fn endpoint_count() -> usize {
    endpoint_paths().len()
}
