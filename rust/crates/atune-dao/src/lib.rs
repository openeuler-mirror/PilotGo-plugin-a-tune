//! 数据访问层，逐一对应 server/dao 下的文件。
//!
//! - `atunemanagedao` 对应 dao/atunemanagedao.go，维护调优模板表。
//! - `resultanalysis` 对应 dao/resultanalysis.go，聚合调优结果分析。
//! - `runresultdao` 对应 dao/runresultdao.go，保存每轮调优运行结果。
//! - `taskdao` 对应 dao/taskdao.go，维护任务与机器关联。
//! - `tunedao` 对应 dao/tunedao.go，维护调优参数与取值。
//! - `schema` 与 `helpers` 提供建表语句与通用 SQL 片段。
pub mod atunemanagedao;
pub mod helpers;
pub mod resultanalysis;
pub mod runresultdao;
pub mod schema;
pub mod taskdao;
pub mod tunedao;

#[cfg(test)]
pub mod tests;
