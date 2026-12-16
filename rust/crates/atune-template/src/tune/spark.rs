//! 对应 server/template/tune/spark.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::SPARK_NOTE;

pub struct SparkApp;

impl SparkApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "spark",
            work_directory("spark.tar.gz", &addr),
            "cd /tmp/tune/spark && sh run_env.sh",
            "",
            "",
        );
        NotesTuneInfo::new(base, SPARK_NOTE)
    }
}

#[cfg(test)]
mod tests {
    use super::SparkApp;

    #[test]
    fn info_is_valid() {
        let info = SparkApp.info();
        assert!(!info.base.tune_name.is_empty());
    }
}
