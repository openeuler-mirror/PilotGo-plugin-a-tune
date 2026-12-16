//! 对应 server/template/tune/nginx.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::NGINX_NOTE;

pub struct NginxApp;

impl NginxApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "nginx",
            work_directory("nginx.tar.gz", &addr),
            "cd /tmp/tune/nginx && sh prepare.sh",
            "cd /tmp/tune/nginx && atune-adm tuning --project nginx --detail nginx_client.yaml",
            "cd /tmp/tune/nginx && atune-adm tuning --restore --project nginx",
        );
        NotesTuneInfo::new(base, NGINX_NOTE)
    }
}

#[cfg(test)]
mod tests {
    use super::NginxApp;

    #[test]
    fn info_is_valid() {
        let info = NginxApp.info();
        assert!(!info.base.tune_name.is_empty());
    }
}
