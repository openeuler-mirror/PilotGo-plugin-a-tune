//! 对应 server/template/tune/fio.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::FIO_NOTE;

pub struct FioApp;

impl FioApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "fio",
            work_directory("fio.tar.gz", &addr),
            "cd /tmp/tune/fio && sh prepare.sh 参数一 参数二",
            "cd /tmp/tune/fio && atune-adm tuning --project fio --detail tuning_fio_client.yaml",
            "cd /tmp/tune/fio && atune-adm tuning --restore --project fio",
        );
        NotesTuneInfo::new(base, FIO_NOTE)
    }
}

#[cfg(test)]
mod tests {
    use super::FioApp;

    #[test]
    fn info_is_valid() {
        let info = FioApp.info();
        assert!(!info.base.tune_name.is_empty());
    }
}
