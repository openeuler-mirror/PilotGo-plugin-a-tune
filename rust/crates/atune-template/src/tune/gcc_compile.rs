//! 对应 server/template/tune/gcc_compile.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};

pub struct GccComplieApp;

impl GccComplieApp {
    pub fn info(&self) -> TuneInfo {
        let addr = config().http_server.addr;
        TuneInfo::new(
            "gcc_compile",
            work_directory("gcc_compile.tar.gz", &addr),
            "cd /tmp/tune/gcc_compile && sh prepare.sh",
            "cd /tmp/tune/gcc_compile && atune-adm tuning --project gcc_compile --detail gcc_compile_client.yaml",
            "cd /tmp/tune/gcc_compile && atune-adm tuning --restore --project gcc_compile",
        )
    }

    pub fn prepare(&self) -> atune_common::error::AtuneResult<()> {
        Ok(())
    }

    pub fn start_tune(&self) -> atune_common::error::AtuneResult<()> {
        Ok(())
    }

    pub fn restore(&self) -> atune_common::error::AtuneResult<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::GccComplieApp;

    #[test]
    fn info_is_valid() {
        let info = GccComplieApp.info();
        assert!(!info.tune_name.is_empty());
    }
}
