//! 对应 server/template/tune/iozone.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::IOZONE_NOTE;

pub struct IozoneApp;

impl IozoneApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "iozone",
            work_directory("iozone.tar.gz", &addr),
            "cd /tmp/tune/fio && sh prepare.sh 参数一 参数二",
            "cd /tmp/tune/fio && atune-adm tuning --project iozone --detail tuning_iozone_client.yaml",
            "cd /tmp/tune/fio && atune-adm tuning --restore --project iozone",
