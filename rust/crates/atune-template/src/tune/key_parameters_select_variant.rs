//! 对应 server/template/tune/key_parameters_select_variant.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};

pub struct KeyParametersSelectVariantApp;

impl KeyParametersSelectVariantApp {
    pub fn info(&self) -> TuneInfo {
        let addr = config().http_server.addr;
        TuneInfo::new(
            "key_parameters_select_variant",
            work_directory("key_parameters_select_variant.tar.gz", &addr),
            "cd /tmp/tune/key_parameters_select_variant && sh prepare.sh",
            "cd /tmp/tune/key_parameters_select_variant && atune-adm tuning --project key_parameters_select_variant --detail key_parameters_select_variant_client.yaml",
            "cd /tmp/tune/key_parameters_select_variant && atune-adm tuning --restore --project key_parameters_select_variant",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::KeyParametersSelectVariantApp;

    #[test]
    fn info_is_valid() {
        let info = KeyParametersSelectVariantApp.info();
        assert!(!info.tune_name.is_empty());
    }
}
