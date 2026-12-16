//! 数据模型，对应 server/model/common.go。
pub mod atune_client;
pub mod command;
pub mod query;
pub mod results;
pub mod run_result;
pub mod task;
pub mod tune;
pub mod tuning_result;

pub use atune_client::AtuneClient;
pub use command::{CommandType, COMMAND_TYPE_PREPARE, COMMAND_TYPE_RESTORE, COMMAND_TYPE_TUNE};
pub use results::Results;
pub use run_result::RunResult;
pub use task::{TaskCommand, Tasks};
pub use tune::Tunes;
pub use tuning_result::{TuningIterResult, TuningResults};
