//! 对应 web/src/main.ts 的启动顺序。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootstrapStep {
    pub order: u32,
    pub action: &'static str,
}

pub fn bootstrap_steps() -> Vec<BootstrapStep> {
    vec![
