//! 对应 server/template/tune/tomcat.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::TOMCAT_NOTE;

pub struct TomcatApp;

impl TomcatApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "tomcat",
            work_directory("tomcat.tar.gz", &addr),
            "cd /tmp/tune/tomcat && sh prepare.sh tomcat_root",
            "cd /tmp/tune/tomcat && atune-adm tuning --project tomcat --detail tomcat.yaml",
            "cd /tmp/tune/tomcat && atune-adm tuning --restore --project tomcat",
        );
        NotesTuneInfo::new(base, TOMCAT_NOTE)
    }
}

#[cfg(test)]
mod tests {
    use super::TomcatApp;

    #[test]
    fn info_is_valid() {
        let info = TomcatApp.info();
        assert!(!info.base.tune_name.is_empty());
    }
}
