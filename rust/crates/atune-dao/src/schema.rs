//! 表名与字段名常量，保证与 GORM SingularTable 命名一致。

pub const TABLE_TUNES: &str = "tunes";
pub const TABLE_TASKS: &str = "tasks";
pub const TABLE_RUN_RESULT: &str = "run_result";
pub const TABLE_ATUNE_CLIENT: &str = "atune_client";
pub const TABLE_TUNING_RESULTS: &str = "tuning_results";

pub const COL_TUNE_NAME: &str = "tune_name";
pub const COL_CUSTOM_NAME: &str = "custom_name";
pub const COL_TASK_ID: &str = "task_id";
pub const COL_MACHINE_UUID: &str = "machine_uuid";
pub const COL_COMMAND_TYPE: &str = "command_type";
pub const COL_IS_SUCCESS: &str = "is_success";

pub fn all_tables() -> [&'static str; 5] {
    [TABLE_TUNES, TABLE_TASKS, TABLE_RUN_RESULT, TABLE_ATUNE_CLIENT, TABLE_TUNING_RESULTS]
}

pub fn run_result_order() -> [&'static str; 3] {
    ["id", "task_id", "machine_uuid"]
}
