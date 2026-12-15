//! 对应 server/template/tune/gcc_compile.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};

pub struct GccComplieApp;

impl GccComplieApp {
    pub fn info(&self) -> TuneInfo {
        let addr = config().http_server.addr;
        TuneInfo::new(
            "gcc_compile",
