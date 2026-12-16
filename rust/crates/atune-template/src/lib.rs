//! 调优模板库，对应 server/template 与 server/template/tune。
//!
//! 目录结构映射：
//! - `enter_tune` 对应 server/template/enter_tune.go，负责 prepare/start/restore 三步。
//! - `tune::common` 对应 server/template/tune/common.go，定义 TuneInfo 与 TuneGroup。
//! - `tune::compress` 等 22 个模块分别对应各调优对象模板。
//!
//! 每个调优对象模块都实现统一的 `get_tune_info` 接口，
//! 返回带 note 的 `NotesTuneInfo` 或不带 note 的 `TuneInfo`。
pub mod enter_tune;
pub mod tune;

pub use enter_tune::{get_tune_info, prepare, restore, start_tune};
pub use tune::common::{NotesTuneInfo, TuneGroup, TuneInfo, TUNE_GROUP_APP};
pub use tune::registry::{all_names, find_entry, tune_entries};
