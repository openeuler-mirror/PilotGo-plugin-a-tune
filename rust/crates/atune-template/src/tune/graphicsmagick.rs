//! 对应 server/template/tune/graphicsmagick.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};

pub struct GraphicsmagickApp;

impl GraphicsmagickApp {
    pub fn info(&self) -> TuneInfo {
        let addr = config().http_server.addr;
        TuneInfo::new(
            "graphicsmagick",
            work_directory("graphicsmagick.tar.gz", &addr),
            "cd /tmp/tune/graphicsmagick && sh prepare.sh",
            "cd /tmp/tune/graphicsmagick && atune-adm tuning --project graphicsmagick --detail gm_client.yaml",
            "cd /tmp/tune/graphicsmagick && atune-adm tuning --restore --project graphicsmagick",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::GraphicsmagickApp;

    #[test]
    fn info_is_valid() {
        let info = GraphicsmagickApp.info();
        assert!(!info.tune_name.is_empty());
    }
}
