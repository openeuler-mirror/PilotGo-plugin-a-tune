//! 对应 server/template/tune/memcached.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};

pub struct MemcachedApp;

impl MemcachedApp {
    pub fn info(&self) -> TuneInfo {
        let addr = config().http_server.addr;
        TuneInfo::new(
            "memcached",
            work_directory("memcached.tar.gz", &addr),
            "cd /tmp/tune/memcached && sh prepare.sh",
            "cd /tmp/tune/memcached_memaslap && atune-adm tuning --project memcached_memaslap --detail memcached_memaslap_client.yaml",
            "cd /tmp/tune/memcached_memaslap && atune-adm tuning --restore --project memcached_memaslap",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::MemcachedApp;

    #[test]
    fn info_is_valid() {
        let info = MemcachedApp.info();
        assert!(!info.tune_name.is_empty());
    }
}
