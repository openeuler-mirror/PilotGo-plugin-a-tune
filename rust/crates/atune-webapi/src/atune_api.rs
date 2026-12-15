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
