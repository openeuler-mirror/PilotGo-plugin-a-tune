//! 表名与字段名常量，保证与 GORM SingularTable 命名一致。

pub const TABLE_TUNES: &str = "tunes";
pub const TABLE_TASKS: &str = "tasks";
pub const TABLE_RUN_RESULT: &str = "run_result";
pub const TABLE_ATUNE_CLIENT: &str = "atune_client";
pub const TABLE_TUNING_RESULTS: &str = "tuning_results";

pub const COL_TUNE_NAME: &str = "tune_name";
pub const COL_CUSTOM_NAME: &str = "custom_name";
pub const COL_TASK_ID: &str = "task_id";
