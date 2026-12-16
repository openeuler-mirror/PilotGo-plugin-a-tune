//! 对应 server/template/tune/tensorflow_train.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};

pub struct TensorflowTrainApp;

impl TensorflowTrainApp {
    pub fn info(&self) -> TuneInfo {
        let addr = config().http_server.addr;
        TuneInfo::new(
            "tensorflow_train",
            work_directory("tensorflow_train.tar.gz", &addr),
            "cd /tmp/tune/tensorflow_train && sh prepare.sh",
            "cd /tmp/tune/tensorflow_train && atune-adm tuning --project tensorflow_train --detail tensorflow_train_client.yaml",
            "cd /tmp/tune/tensorflow_train && atune-adm tuning --restore --project tensorflow_train",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::TensorflowTrainApp;

    #[test]
    fn info_is_valid() {
        let info = TensorflowTrainApp.info();
        assert!(!info.tune_name.is_empty());
    }
}
