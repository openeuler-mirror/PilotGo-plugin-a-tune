//! 调优模板注册表，等价于 enter_tune.go 的 switch 分支与 GetAtuneAll 列表。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TuneEntry {
    pub name: &'static str,
    pub module: &'static str,
    pub has_note: bool,
}

pub fn tune_entries() -> Vec<TuneEntry> {
    vec![
