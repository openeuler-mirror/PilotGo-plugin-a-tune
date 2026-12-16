//! 对应 server/template/tune/key_parameters_select.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};

pub struct KeyParametersSelectApp;

impl KeyParametersSelectApp {
    pub fn info(&self) -> TuneInfo {
        let addr = config().http_server.addr;
        TuneInfo::new(
            "key_parameters_select",
            work_directory("key_parameters_select.tar.gz", &addr),
            "cd /tmp/tune/key_parameters_select && sh prepare.sh",
            "cd /tmp/tune/key_parameters_select && atune-adm tuning --project key_parameters_select --detail key_parameters_select_client.yaml",
            "cd /tmp/tune/key_parameters_select && atune-adm tuning --restore --project key_parameters_select",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::KeyParametersSelectApp;

    #[test]
    fn info_is_valid() {
        let info = KeyParametersSelectApp.info();
        assert!(!info.tune_name.is_empty());
    }
}
