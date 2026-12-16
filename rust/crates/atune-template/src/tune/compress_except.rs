//! 对应 server/template/tune/compress_except.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};

pub struct CompressExceptApp;

impl CompressExceptApp {
    pub fn info(&self) -> TuneInfo {
        let addr = config().http_server.addr;
        TuneInfo::new(
            "compress_Except_example",
            work_directory("compress_Except_example.tar.gz", &addr),
            "cd /tmp/tune/compress_Except_example && sh prepare.sh enwik8.zip",
            "cd /tmp/tune/compress_Except_example && atune-adm tuning --project compress_Except_example --detail compress_Except_example_client.yaml",
            "cd /tmp/tune/compress_Except_example && atune-adm tuning --restore --project compress_Except_example",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::CompressExceptApp;

    #[test]
    fn info_is_valid() {
        let info = CompressExceptApp.info();
        assert!(!info.tune_name.is_empty());
    }
}
