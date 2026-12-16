//! 对应 server/template/tune/mariadb.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::MARIADB_NOTE;

pub struct MariadbApp;

impl MariadbApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "mariadb",
            work_directory("mariadb.tar.gz", &addr),
            "cd /tmp/tune/mariadb && sh prepare.sh 25",
            "cd /tmp/tune/mariadb && atune-adm tuning --project mariadb --detail mariadb_client.yaml",
            "cd /tmp/tune/mariadb && atune-adm tuning --restore --project mariadb",
        );
        NotesTuneInfo::new(base, MARIADB_NOTE)
    }
}

#[cfg(test)]
mod tests {
    use super::MariadbApp;

    #[test]
    fn info_is_valid() {
        let info = MariadbApp.info();
        assert!(!info.base.tune_name.is_empty());
    }
}
