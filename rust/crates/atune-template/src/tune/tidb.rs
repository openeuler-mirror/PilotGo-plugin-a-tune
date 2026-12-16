//! 对应 server/template/tune/tidb.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::TIDB_NOTE;

pub struct TidbApp;

impl TidbApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "tidb",
            work_directory("tidb.tar.gz", &addr),
            "cd /tmp/tune/tidb && sh prepare.sh",
            "cd /tmp/tune/tidb && atune-adm tuning --project tidb --detail tidb_client.yaml",
            "cd /tmp/tune/tidb && atune-adm tuning --restore --project tidb",
        );
        NotesTuneInfo::new(base, TIDB_NOTE)
    }
}

#[cfg(test)]
mod tests {
    use super::TidbApp;

    #[test]
    fn info_is_valid() {
        let info = TidbApp.info();
        assert!(!info.base.tune_name.is_empty());
    }
}
