//! 控制器层单元测试与样例数据。
use atune_model::query::{CreateTaskForm, InstallForm, StartTaskForm};
use atune_model::Tunes;

use crate::response;

pub fn sample_tune() -> Tunes {
    Tunes {
        tune_name: "nginx".to_string(),
        custom_name: "web".to_string(),
        description: "nginx 调优".to_string(),
        work_directory: "cd /tmp/tune/nginx".to_string(),
        prepare: "sh prepare.sh".to_string(),
        tune: "atune-adm tuning --project nginx".to_string(),
        restore: "atune-adm tuning --restore --project nginx".to_string(),
        ..Tunes::default()
    }
}

pub fn sample_install() -> InstallForm {
    InstallForm { uuids: vec!["uuid-1".to_string()] }
}

pub fn sample_start() -> StartTaskForm {
    StartTaskForm { tune_id: 1, task_id: 1 }
}

pub fn sample_create() -> CreateTaskForm {
    CreateTaskForm {
        machine_uuids: vec!["uuid-1".to_string()],
        tune_id: 1,
        task_name: "demo".to_string(),
        description: "demo task".to_string(),
    }
}

