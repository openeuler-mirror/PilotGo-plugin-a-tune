//! 对应 server/template/tune/go_gc.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};

pub struct GoGcApp;

impl GoGcApp {
    pub fn info(&self) -> TuneInfo {
        let addr = config().http_server.addr;
        TuneInfo::new(
            "go_gc",
            work_directory("go_gc.tar.gz", &addr),
            "cd /tmp/tune/go_gc && sh prepare.sh",
            "cd /tmp/tune/go_gc && atune-adm tuning --project go_gc --detail go_gc_client.yaml",
            "cd /tmp/tune/go_gc && atune-adm tuning --restore --project go_gc",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::GoGcApp;

    #[test]
    fn info_is_valid() {
        let info = GoGcApp.info();
        assert!(!info.tune_name.is_empty());
    }
}
