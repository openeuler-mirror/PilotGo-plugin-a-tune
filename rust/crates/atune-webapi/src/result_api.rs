//! 对应 web/src/api/result.ts。
use serde_json::Value;

use crate::request::RequestSpec;

/// 获取任务结果详情
pub fn get_task_detail(data: Value) -> RequestSpec {
    RequestSpec::get("/plugin/atune/result", Some(data))
}

/// 获取调优结果详情
