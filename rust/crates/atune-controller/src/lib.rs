//! axum HTTP 处理器，逐一对应 server/controller 下的文件。
//!
//! - `atunemanage` 对应 controller/atunemanage.go，处理调优模板管理接口。
//! - `runresult` 对应 controller/runresult.go，处理调优结果与日志下载。
//! - `task` 对应 controller/task.go，处理调优任务的增删改查。
//! - `tune` 对应 controller/tune.go，处理单机调优与参数下发。
//! - `response` 与 `extract` 提供统一响应与请求参数解析。
pub mod atunemanage;
pub mod extract;
pub mod response;
pub mod runresult;
pub mod task;
pub mod tune;

#[cfg(test)]
pub mod tests;

pub use response::{fail, success};
