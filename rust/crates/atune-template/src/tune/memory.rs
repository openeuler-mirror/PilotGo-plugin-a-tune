//! 对应 server/template/tune/memory.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};

pub struct MemoryApp;

impl MemoryApp {
    pub fn info(&self) -> TuneInfo {
        let addr = config().http_server.addr;
        TuneInfo::new(
            "memory",
            work_directory("memory.tar.gz", &addr),
            "cd /tmp/tune/memory && sh prepare.sh",
            "cd /tmp/tune/stream && atune-adm tuning --project stream --detail tuning_stream_client.yaml",
            "cd /tmp/tune/stream && atune-adm tuning --restore --project stream",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::MemoryApp;

    #[test]
    fn info_is_valid() {
        let info = MemoryApp.info();
        assert!(!info.tune_name.is_empty());
    }
}
