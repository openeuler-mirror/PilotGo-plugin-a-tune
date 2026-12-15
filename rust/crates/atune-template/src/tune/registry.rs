//! 调优模板注册表，等价于 enter_tune.go 的 switch 分支与 GetAtuneAll 列表。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TuneEntry {
    pub name: &'static str,
    pub module: &'static str,
    pub has_note: bool,
}

pub fn tune_entries() -> Vec<TuneEntry> {
    vec![
        TuneEntry { name: "compress", module: "compress", has_note: false },
        TuneEntry { name: "compress_Except_example", module: "compress_except", has_note: false },
        TuneEntry { name: "ffmpeg", module: "ffmpeg", has_note: true },
        TuneEntry { name: "fio", module: "fio", has_note: true },
        TuneEntry { name: "gcc_compile", module: "gcc_compile", has_note: false },
        TuneEntry { name: "go_gc", module: "go_gc", has_note: false },
        TuneEntry { name: "graphicsmagick", module: "graphicsmagick", has_note: false },
        TuneEntry { name: "iozone", module: "iozone", has_note: true },
        TuneEntry { name: "kafka", module: "kafka", has_note: true },
        TuneEntry { name: "key_parameters_select", module: "key_parameters_select", has_note: false },
        TuneEntry { name: "key_parameters_select_variant", module: "key_parameters_select_variant", has_note: false },
