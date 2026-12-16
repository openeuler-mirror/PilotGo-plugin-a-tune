//! 对应 server/template/tune/redis.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::REDIS_NOTE;

pub struct RedisApp;

impl RedisApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "redis",
            work_directory("redis.tar.gz", &addr),
            "cd /tmp/tune/redis && sh prepare.sh",
            "cd /tmp/tune/redis && atune-adm tuning --project redis --detail ./redis_client.yaml",
            "cd /tmp/tune/redis && atune-adm tuning --restore --project redis",
        );
        NotesTuneInfo::new(base, REDIS_NOTE)
    }
}

#[cfg(test)]
mod tests {
    use super::RedisApp;

    #[test]
    fn info_is_valid() {
        let info = RedisApp.info();
        assert!(!info.base.tune_name.is_empty());
    }
}
