//! 对应 web/src/api/result.ts。
use serde_json::Value;

use crate::request::RequestSpec;

/// 获取任务结果详情
pub fn get_task_detail(data: Value) -> RequestSpec {
    RequestSpec::get("/plugin/atune/result", Some(data))
}

/// 获取调优结果详情
pub fn get_tune_result(data: Value) -> RequestSpec {
    RequestSpec::get("/plugin/atune/tune_result", Some(data))
}

pub fn result_endpoints() -> Vec<&'static str> {
    vec!["/plugin/atune/result", "/plugin/atune/tune_result"]
}

pub fn result_endpoint_count() -> usize {
    result_endpoints().len()
}
