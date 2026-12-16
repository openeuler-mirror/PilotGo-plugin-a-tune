//! 对应 server/template/tune/open_gauss.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::OPEN_GAUSS_NOTE;

pub struct OpenGaussApp;

impl OpenGaussApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "openGauss",
            work_directory("openGauss.tar.gz", &addr),
            "cd /tmp/tune/openGauss && sh prepare.sh",
            "cd /tmp/tune/openGauss_tpcc && atune-adm tuning --project openGauss_tpcc --detail openGauss_client.yaml",
            "cd /tmp/tune/openGauss_tpcc && atune-adm tuning --restore --project openGauss_tpcc",
        );
        NotesTuneInfo::new(base, OPEN_GAUSS_NOTE)
    }
}

#[cfg(test)]
mod tests {
    use super::OpenGaussApp;

    #[test]
    fn info_is_valid() {
        let info = OpenGaussApp.info();
        assert!(!info.base.tune_name.is_empty());
    }
}
