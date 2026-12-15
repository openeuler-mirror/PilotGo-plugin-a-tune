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
