//! 对应 web/src/main.ts 的启动顺序。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootstrapStep {
    pub order: u32,
    pub action: &'static str,
}

pub fn bootstrap_steps() -> Vec<BootstrapStep> {
    vec![
        BootstrapStep { order: 1, action: "import main.css" },
        BootstrapStep { order: 2, action: "createApp(App)" },
        BootstrapStep { order: 3, action: "register el-dialog" },
        BootstrapStep { order: 4, action: "register my-table" },
        BootstrapStep { order: 5, action: "register my-button" },
        BootstrapStep { order: 6, action: "use pinia" },
        BootstrapStep { order: 7, action: "use router" },
        BootstrapStep { order: 8, action: "use ElementPlus" },
        BootstrapStep { order: 9, action: "mount #app" },
    ]
}

pub fn mount_selector() -> &'static str {
    "#app"
}

pub fn plugin_base() -> &'static str {
    "/plugin/atune/"
}

pub fn history_base(runtime_value: Option<&str>) -> String {
    runtime_value.unwrap_or("/").to_string()
}

pub fn step_names() -> Vec<&'static str> {
    bootstrap_steps().into_iter().map(|step| step.action).collect()
}
