//! 对应 server/template/tune/mysql_sysbench.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::MYSQL_SYSBENCH_NOTE;

pub struct MysqlSysbenchApp;

impl MysqlSysbenchApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "mysql_sysbench",
            work_directory("mysql_sysbench.tar.gz", &addr),
            "cd /tmp/tune/mysql_sysbench && sh prepare.sh",
            "cd /tmp/tune/mysql_sysbench && atune-adm tuning --project mysql_sysbench --detail mysql_sysbench_client.yaml",
            "cd /tmp/tune/mysql_sysbench && atune-adm tuning --restore --project mysql_sysbench",
