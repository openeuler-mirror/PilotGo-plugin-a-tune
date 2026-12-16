//! 对应 server/template/tune/kafka.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::KAFKA_NOTE;

pub struct KafkaApp;

impl KafkaApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "kafka",
            work_directory("kafka.tar.gz", &addr),
            "cd /tmp/tune/kafka && sh prepare.sh",
            "cd /tmp/tune/kafka && atune-adm tuning --project kafka --detail ./kafka_client.yaml",
            "cd /tmp/tune/kafka && atune-adm tuning --restore --project kafka",
        );
        NotesTuneInfo::new(base, KAFKA_NOTE)
    }
}

#[cfg(test)]
mod tests {
    use super::KafkaApp;

    #[test]
    fn info_is_valid() {
        let info = KafkaApp.info();
        assert!(!info.base.tune_name.is_empty());
    }
}
