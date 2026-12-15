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
        TuneEntry { name: "mariadb", module: "mariadb", has_note: true },
        TuneEntry { name: "memcached", module: "memcached", has_note: false },
        TuneEntry { name: "memory", module: "memory", has_note: false },
        TuneEntry { name: "mysql_sysbench", module: "mysql_sysbench", has_note: true },
        TuneEntry { name: "nginx", module: "nginx", has_note: true },
        TuneEntry { name: "openGauss", module: "open_gauss", has_note: true },
        TuneEntry { name: "redis", module: "redis", has_note: true },
        TuneEntry { name: "spark", module: "spark", has_note: true },
        TuneEntry { name: "tensorflow_train", module: "tensorflow_train", has_note: false },
        TuneEntry { name: "tidb", module: "tidb", has_note: true },
        TuneEntry { name: "tomcat", module: "tomcat", has_note: true },
    ]
}

pub fn all_names() -> Vec<&'static str> {
    tune_entries().iter().map(|entry| entry.name).collect()
}

pub fn find_entry(name: &str) -> Option<TuneEntry> {
    tune_entries().into_iter().find(|entry| entry.name == name)
}

pub fn note_tunes() -> Vec<&'static str> {
    tune_entries()
        .into_iter()
        .filter(|entry| entry.has_note)
        .map(|entry| entry.name)
        .collect()
}

pub fn count() -> usize {
    tune_entries().len()
}
