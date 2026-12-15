//! 自动迁移，对应 MysqldbInit 中的 AutoMigrate 调用。
use atune_common::error::AtuneResult;

use crate::sql;
use crate::store;

#[derive(Debug, Clone, Copy)]
pub struct TableMigration {
    pub table: &'static str,
    pub columns: &'static [&'static str],
}

pub fn tables() -> Vec<TableMigration> {
    vec![
        TableMigration {
            table: "tunes",
            columns: &["id", "tune_name", "custom_name", "description", "create_time",
                "update_time", "work_directory", "prepare", "tune", "restore", "notes"],
        },
        TableMigration {
            table: "run_result",
            columns: &["id", "task_id", "machine_uuid", "command_type", "start_time",
                "end_time", "retcode", "stdout", "is_success"],
        },
        TableMigration {
            table: "tasks",
            columns: &["id", "tune_id", "task_name", "description", "task_status",
                "create_time", "update_time", "success_count", "uuid_count"],
        },
        TableMigration {
            table: "atune_client",
            columns: &["id", "machine_uuid"],
        },
        TableMigration {
            table: "tuning_results",
            columns: &["id", "task_id", "machine_uuid", "tuning_result",
                "final_optimization_result", "final_evaluation_value", "baseline_performance"],
        },
    ]
}

pub fn run_all() -> AtuneResult<Vec<String>> {
    let statements = tables()
        .into_iter()
        .map(|migration| sql::create_table_sql(migration.table, migration.columns))
        .collect::<Vec<_>>();
    store::mark_initialized();
    Ok(statements)
}

pub fn migrate_tunes() -> String {
    sql::create_table_sql("tunes", tables()[0].columns)
}
