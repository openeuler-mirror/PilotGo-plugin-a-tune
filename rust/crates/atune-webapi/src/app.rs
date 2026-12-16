//! 对应 web/src/App.vue 与 main.ts 中的应用装配。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppComponent {
    pub name: String,
    pub tag: String,
    pub source: String,
}

impl AppComponent {
    pub fn new(name: &str, tag: &str, source: &str) -> Self {
        Self { name: name.to_string(), tag: tag.to_string(), source: source.to_string() }
    }
}

pub fn default_components() -> Vec<AppComponent> {
    vec![
        AppComponent::new("el-dialog", "ElDialog", "element-plus"),
        AppComponent::new("my-table", "MyTable", "@/components/table.vue"),
        AppComponent::new("my-button", "MyButton", "@/components/myButton.vue"),
    ]
}

pub fn locale() -> &'static str {
    "element-plus/es/locale/lang/zh-cn"
}

pub fn mount_target() -> &'static str {
    "#app"
}

pub fn app_css() -> &'static str {
    "./assets/main.css"
}

pub fn app_class() -> &'static str {
    "app"
}

pub fn registered_names() -> Vec<String> {
    default_components().into_iter().map(|component| component.name).collect()
}
