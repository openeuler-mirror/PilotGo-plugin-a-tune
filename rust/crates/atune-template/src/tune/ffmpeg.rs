//! 对应 server/template/tune/ffmpeg.go。
use atune_config::loader::config;
use super::common::{work_directory, NotesTuneInfo, TuneInfo};
use super::notes::FFMPEG_NOTE;

pub struct FfmpegApp;

impl FfmpegApp {
    pub fn info(&self) -> NotesTuneInfo {
        let addr = config().http_server.addr;
        let base = TuneInfo::new(
            "ffmpeg",
            work_directory("ffmpeg.tar.gz", &addr),
            "cd /tmp/tune/ffmpeg && sh prepare.sh",
            "cd /tmp/tune/ffmpeg && atune-adm tuning --project ffmpeg --detail ffmpeg_client.yaml",
            "cd /tmp/tune/ffmpeg && atune-adm tuning --restore --project ffmpeg",
        );
        NotesTuneInfo::new(base, FFMPEG_NOTE)
    }
}

#[cfg(test)]
mod tests {
    use super::FfmpegApp;

    #[test]
    fn info_is_valid() {
        let info = FfmpegApp.info();
        assert!(!info.base.tune_name.is_empty());
    }
}
