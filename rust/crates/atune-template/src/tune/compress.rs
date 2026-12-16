//! 对应 server/template/tune/compress.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};

pub struct CompressApp;

impl CompressApp {
    pub fn info(&self) -> TuneInfo {
        let addr = config().http_server.addr;
        TuneInfo::new(
            "compress",
            work_directory("compress.tar.gz", &addr),
            "cd /tmp/tune/compress && sh prepare.sh enwik8.zip",
            "cd /tmp/tune/compress && atune-adm tuning --project compress --detail compress_client.yaml",
            "cd /tmp/tune/compress && atune-adm tuning --restore --project compress",
